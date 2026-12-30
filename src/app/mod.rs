//! Aplicativo do Windows: bandeja, atalhos globais, paleta e janela de configurações.
mod atalhos;
mod autostart;
mod clip;
mod fluxo;
mod keys;
mod rede;
mod toast;
mod ui;

use tweakcase::atualizacao::{self, Resultado};
use tweakcase::config::{self, Config};
use tweakcase::convert::{self, MODOS};
use atalhos::{Acao, Atalhos};
use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tao::dpi::{LogicalSize, PhysicalPosition};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget};
use tao::platform::windows::WindowBuilderExtWindows;
use tao::window::{Window, WindowBuilder};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};
use ui::{Origem, Tela};
use windows::core::{w, HSTRING};
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, POINT};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, MessageBoxW, IDYES, MB_ICONINFORMATION, MB_OK, MB_SETFOREGROUND, MB_TOPMOST, MB_YESNO, SW_SHOWNORMAL};

enum Ev {
    Hotkey(u32),
    Menu(String),
    AbrirConfig,
    Ipc(Origem, String),
    Paleta(String),
    /// Resultado da verificação de versão; o número é o id da chamada da tela de configurações (0 = menu da bandeja).
    Atualizacao(u64, Result<Resultado, String>),
}

impl From<(Origem, String)> for Ev {
    fn from((o, s): (Origem, String)) -> Self {
        Ev::Ipc(o, s)
    }
}

/// Estado compartilhado entre a thread da interface e as threads que capturam/colam.
struct Comum {
    cfg: Mutex<Config>,
    ocupado: AtomicBool,
    pendente: Mutex<Option<fluxo::Captura>>,
    aviso: toast::Toast,
}

impl Comum {
    fn cfg(&self) -> Config {
        self.cfg.lock().map(|c| c.clone()).unwrap_or_default()
    }
    /// Avisos de erro (`forte`) aparecem sempre; os demais respeitam a opção "indicador".
    fn avisar(&self, msg: &str, ms: u64, forte: bool) {
        if forte || self.cfg().indicador {
            self.aviso.mostrar(msg, ms);
        }
    }
}

// ---- Arquivos ---------------------------------------------------------------------------------
fn arquivo_config() -> PathBuf {
    dirs::config_dir().unwrap_or_else(std::env::temp_dir).join("TweakCase").join("config.json")
}

/// Configuração da versão anterior do programa (quando se chamava AlterCase).
fn arquivo_config_antigo() -> PathBuf {
    dirs::config_dir().unwrap_or_else(std::env::temp_dir).join("AlterCase").join("config.json")
}

fn ler_config(p: &std::path::Path) -> Option<Config> {
    let s = std::fs::read_to_string(p).ok()?;
    let v = serde_json::from_str::<Value>(&s).ok()?;
    Some(config::normalizar(&v))
}

/// Lê a configuração. Na primeira execução depois da troca de nome, aproveita a do AlterCase
/// (a pasta antiga fica como está: o programa não apaga dados do usuário).
fn carregar_config() -> Config {
    if let Some(c) = ler_config(&arquivo_config()) {
        return c;
    }
    match ler_config(&arquivo_config_antigo()) {
        Some(c) => {
            gravar_config(&c);
            c
        }
        None => Config::default(),
    }
}

fn gravar_config(c: &Config) {
    let p = arquivo_config();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(s) = serde_json::to_string_pretty(c) {
        let _ = std::fs::write(p, s + "\n");
    }
}

fn bonito(acc: &str) -> String {
    acc.replace("CommandOrControl", "Ctrl").replace("Super", "Win")
}

// ---- Ações (rodam em threads próprias, para não travar a interface) ----------------------------
fn aplicar_modo(comum: &Comum, cfg: &Config, cap: &fluxo::Captura, modo: &str) -> Result<(), String> {
    let m = convert::modo(modo).ok_or_else(|| format!("modo desconhecido: {modo}"))?;
    if m.acao {
        let msg = fluxo::informar(cfg, cap, modo)?;
        comum.avisar(&msg, 3500, true);
    } else {
        fluxo::colar(cfg, cap, modo)?;
        comum.avisar("✓ Convertido", 1100, false);
    }
    Ok(())
}

fn iniciar_acao(comum: Arc<Comum>, proxy: EventLoopProxy<Ev>, acao: Acao) {
    if comum.ocupado.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let cfg = comum.cfg();
        let r = (|| -> Result<bool, String> {
            let cap = fluxo::capturar(&cfg)?;
            if cap.texto.is_empty() {
                clip::restaurar(&cap.anterior);
                comum.avisar("Nenhum texto selecionado.", 1500, true);
                return Ok(false);
            }
            match acao {
                Acao::Direto(modo) => {
                    aplicar_modo(&comum, &cfg, &cap, &modo)?;
                    Ok(false)
                }
                Acao::Paleta => {
                    let trecho: String = cap.texto.chars().take(80).collect();
                    if let Ok(mut p) = comum.pendente.lock() {
                        *p = Some(cap);
                    }
                    let _ = proxy.send_event(Ev::Paleta(trecho));
                    Ok(true) // continua "ocupado" até a escolha ou o cancelamento
                }
            }
        })();
        match r {
            Ok(true) => {}
            Ok(false) => comum.ocupado.store(false, Ordering::SeqCst),
            Err(e) => {
                comum.avisar(&format!("Falha: {e}"), 4000, true);
                comum.ocupado.store(false, Ordering::SeqCst);
            }
        }
    });
}

fn aplicar_escolha(comum: Arc<Comum>, modo: String) {
    let cap = comum.pendente.lock().ok().and_then(|mut p| p.take());
    std::thread::spawn(move || {
        // Dá tempo de o foco voltar ao programa de origem depois que a paleta some.
        std::thread::sleep(std::time::Duration::from_millis(200));
        if let Some(cap) = cap {
            let cfg = comum.cfg();
            if let Err(e) = aplicar_modo(&comum, &cfg, &cap, &modo) {
                comum.avisar(&format!("Falha: {e}"), 4000, true);
            }
        }
        comum.ocupado.store(false, Ordering::SeqCst);
    });
}

/// Só age se ainda há uma captura pendente. Depois de uma escolha, a perda de foco da paleta
/// também chama isto, e não deve liberar o "ocupado" enquanto a colagem ainda está rodando.
fn cancelar_paleta(comum: &Comum) {
    if let Some(cap) = comum.pendente.lock().ok().and_then(|mut p| p.take()) {
        clip::restaurar(&cap.anterior);
        comum.ocupado.store(false, Ordering::SeqCst);
    }
}

// ---- Interface ---------------------------------------------------------------------------------
struct App {
    comum: Arc<Comum>,
    proxy: EventLoopProxy<Ev>,
    atalhos: Atalhos,
    paleta: Option<Tela>,
    paleta_carregada: bool,
    paleta_focada: bool,
    trecho_pendente: Option<String>,
    config: Option<Tela>,
    config_focada: bool,
    tray: Option<TrayIcon>,
    item_paleta: MenuItem,
    item_atalhos: MenuItem,
    item_iniciar: CheckMenuItem,
    verificando: Arc<AtomicBool>,
}

fn lista_modos() -> Value {
    Value::Array(
        MODOS.iter().map(|m| json!({ "id": m.id, "key": m.tecla.to_string(), "label": m.rotulo, "desc": m.descricao })).collect(),
    )
}

fn responder(tela: &Tela, id: u64, valor: &Value) {
    let _ = tela.webview.evaluate_script(&format!("window.__resp({id},{valor})"));
}

fn centralizar(janela: &Window, alvo: &EventLoopWindowTarget<Ev>) {
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    let monitor = alvo
        .available_monitors()
        .find(|m| {
            let (pos, s) = (m.position(), m.size());
            p.x >= pos.x && p.x < pos.x + s.width as i32 && p.y >= pos.y && p.y < pos.y + s.height as i32
        })
        .or_else(|| alvo.primary_monitor());
    if let Some(m) = monitor {
        let s = janela.outer_size();
        let x = m.position().x + (m.size().width as i32 - s.width as i32) / 2;
        let y = m.position().y + (m.size().height as i32 - s.height as i32) / 3;
        janela.set_outer_position(PhysicalPosition::new(x, y));
    }
}

impl App {
    fn falhas_aviso(&self, falhas: &[String]) {
        if !falhas.is_empty() {
            let lista: Vec<String> = falhas.iter().map(|f| bonito(f)).collect();
            self.comum.avisar(&format!("Atalhos já em uso por outro programa: {}", lista.join(", ")), 6000, true);
        }
    }

    fn reativar_atalhos(&mut self) -> Vec<String> {
        let cfg = self.comum.cfg();
        let r = self.atalhos.registrar(&cfg);
        self.item_atalhos.set_text(self.atalhos.resumo());
        r
    }

    fn atualizar_menu(&self) {
        let cfg = self.comum.cfg();
        self.item_paleta.set_text(format!("Paleta: {}", bonito(&cfg.paleta)));
        self.item_iniciar.set_checked(autostart::ativo());
    }

    fn mostrar_paleta(&mut self, alvo: &EventLoopWindowTarget<Ev>, trecho: String) {
        if self.paleta.is_none() {
            let jb = WindowBuilder::new()
                .with_title("TweakCase")
                .with_decorations(false)
                .with_always_on_top(true)
                .with_resizable(false)
                .with_visible(false)
                .with_skip_taskbar(true)
                .with_inner_size(LogicalSize::new(360.0, 620.0));
            match ui::criar(alvo, self.proxy.clone(), Origem::Paleta, jb, ui::PALETA_HTML) {
                Ok(t) => {
                    self.paleta = Some(t);
                    self.paleta_carregada = false;
                }
                Err(e) => {
                    cancelar_paleta(&self.comum);
                    self.comum.avisar(&format!("Falha: {e}"), 6000, true);
                    return;
                }
            }
        }
        let Some(t) = &self.paleta else { return };
        centralizar(&t.janela, alvo);
        self.paleta_focada = false;
        t.janela.set_visible(true);
        t.janela.set_focus();
        let _ = t.webview.focus(); // sem isso o WebView2 não recebe as teclas
        if self.paleta_carregada {
            let js = serde_json::to_string(&trecho).unwrap_or_else(|_| "\"\"".into());
            let _ = t.webview.evaluate_script(&format!("window.__selecao({js})"));
        } else {
            self.trecho_pendente = Some(trecho); // enviado quando a página pedir a lista de modos
        }
    }

    fn esconder_paleta(&self) {
        if let Some(t) = &self.paleta {
            t.janela.set_visible(false);
        }
    }

    fn abrir_config(&mut self, alvo: &EventLoopWindowTarget<Ev>) {
        if let Some(t) = &self.config {
            t.janela.set_visible(true);
            t.janela.set_focus();
            return;
        }
        let jb = WindowBuilder::new()
            .with_title("TweakCase — Configurações")
            .with_inner_size(LogicalSize::new(700.0, 760.0));
        match ui::criar(alvo, self.proxy.clone(), Origem::Config, jb, ui::CONFIG_HTML) {
            Ok(t) => self.config = Some(t),
            Err(e) => self.comum.avisar(&format!("Falha: {e}"), 6000, true),
        }
    }

    fn fechar_config(&mut self) {
        self.config = None;
        self.config_focada = false;
        let f = self.reativar_atalhos();
        self.falhas_aviso(&f);
    }

    /// Dispara a consulta de versão em outra thread. Devolve `false` se já havia uma em andamento.
    fn iniciar_verificacao(&self, id: u64) -> bool {
        if self.verificando.swap(true, Ordering::SeqCst) {
            return false;
        }
        let proxy = self.proxy.clone();
        let flag = self.verificando.clone();
        std::thread::spawn(move || {
            let r = rede::ultima_release().and_then(|j| atualizacao::analisar(&j));
            flag.store(false, Ordering::SeqCst);
            let _ = proxy.send_event(Ev::Atualizacao(id, r));
        });
        true
    }

    /// Mostra o resultado: na tela de configurações (id > 0) ou, se veio do menu da bandeja, em aviso/caixa.
    fn resultado_atualizacao(&self, id: u64, r: Result<Resultado, String>) {
        if id > 0 {
            let resp = match &r {
                Ok(Resultado::Atualizado { atual }) => json!({ "estado": "atualizado", "atual": atual }),
                Ok(Resultado::Nova { versao, atual, url }) => json!({ "estado": "nova", "versao": versao, "atual": atual, "url": url }),
                Err(e) => json!({ "estado": "erro", "msg": e }),
            };
            if let Some(t) = &self.config {
                responder(t, id, &resp);
            }
            return;
        }
        match r {
            Err(e) => self.comum.aviso.mostrar(&format!("Não foi possível verificar atualizações: {e}."), 5000),
            Ok(Resultado::Atualizado { atual }) => {
                self.comum.aviso.mostrar(&format!("Você já usa a versão mais recente ({atual})."), 3500)
            }
            Ok(Resultado::Nova { versao, atual, url }) => {
                // A caixa de mensagem bloqueia a thread que a abre; por isso vai para uma thread própria.
                std::thread::spawn(move || {
                    let texto = HSTRING::from(format!(
                        "Há uma nova versão do TweakCase: {versao} (você usa a {atual}).\n\nAbrir a página de download no navegador?"
                    ));
                    let ok = unsafe { MessageBoxW(None, &texto, w!("TweakCase"), MB_YESNO | MB_ICONINFORMATION | MB_SETFOREGROUND | MB_TOPMOST) };
                    if ok == IDYES {
                        abrir_no_navegador(&url);
                    }
                });
            }
        }
    }

    fn ipc(&mut self, origem: Origem, corpo: &str) {
        let Ok(v) = serde_json::from_str::<Value>(corpo) else { return };
        let id = v["id"].as_u64().unwrap_or(0);
        match (origem, v["t"].as_str().unwrap_or("")) {
            (Origem::Paleta, "modos") => {
                if let Some(t) = &self.paleta {
                    responder(t, id, &lista_modos());
                    self.paleta_carregada = true;
                    if let Some(trecho) = self.trecho_pendente.take() {
                        let js = serde_json::to_string(&trecho).unwrap_or_else(|_| "\"\"".into());
                        let _ = t.webview.evaluate_script(&format!("window.__selecao({js})"));
                    }
                }
            }
            (Origem::Paleta, "escolher") => {
                let modo = v["modo"].as_str().unwrap_or("").to_string();
                self.esconder_paleta();
                if convert::modo(&modo).is_some() {
                    aplicar_escolha(self.comum.clone(), modo);
                } else {
                    cancelar_paleta(&self.comum);
                }
            }
            (Origem::Paleta, "fechar") => {
                self.esconder_paleta();
                cancelar_paleta(&self.comum);
            }
            (Origem::Config, "cfg:ler") => {
                let cfg = self.comum.cfg();
                let resp = json!({
                    "cfg": cfg,
                    "padrao": Config::default(),
                    "iniciar": autostart::ativo(),
                    "modos": lista_modos(),
                    "diag": self.atalhos.diagnostico(),
                    "sobre": { "versao": tweakcase::sobre::VERSAO, "data": tweakcase::sobre::DATA, "site": tweakcase::sobre::SITE, "autor": tweakcase::sobre::AUTOR },
                });
                if let Some(t) = &self.config {
                    responder(t, id, &resp);
                }
            }
            (Origem::Config, "cfg:salvar") => {
                let nova = config::normalizar(&v["cfg"]);
                let erros = config::validar(&nova);
                let resp = if erros.is_empty() {
                    gravar_config(&nova);
                    autostart::definir(v["iniciar"].as_bool() == Some(true));
                    if let Ok(mut c) = self.comum.cfg.lock() {
                        *c = nova.clone();
                    }
                    let falhas = self.atalhos.registrar(&nova); // testa o registro de verdade
                    if self.config_focada {
                        self.atalhos.suspender(); // a janela em foco precisa receber as teclas
                    }
                    self.atualizar_menu();
                    json!({ "ok": true, "falhas": falhas.iter().map(|f| bonito(f)).collect::<Vec<_>>(), "cfg": nova })
                } else {
                    json!({ "ok": false, "erros": erros })
                };
                if let Some(t) = &self.config {
                    responder(t, id, &resp);
                }
            }
            (Origem::Config, "cfg:fechar") => self.fechar_config(),
            (Origem::Config, "diag:ler") => {
                let resp = self.atalhos.diagnostico();
                if let Some(t) = &self.config {
                    responder(t, id, &resp);
                }
            }
            (Origem::Config, "diag:testar") => {
                // Tenta registrar de novo, de verdade; com a janela em foco os atalhos voltam a ficar suspensos.
                let _ = self.reativar_atalhos();
                if self.config_focada {
                    self.atalhos.suspender();
                }
                let resp = self.atalhos.diagnostico();
                if let Some(t) = &self.config {
                    responder(t, id, &resp);
                }
            }
            (Origem::Config, "atualizar:verificar") => {
                if !self.iniciar_verificacao(id) {
                    let resp = json!({ "estado": "erro", "msg": "já há uma verificação em andamento" });
                    if let Some(t) = &self.config {
                        responder(t, id, &resp);
                    }
                }
            }
            (Origem::Config, "abrir") => {
                if let Some(url) = v["url"].as_str() {
                    abrir_no_navegador(url);
                }
            }
            _ => {}
        }
    }
}

fn icone() -> Option<Icon> {
    let dec = png::Decoder::new(std::io::Cursor::new(include_bytes!("../../assets/icon-bandeja.png").as_slice()));
    let mut leitor = dec.read_info().ok()?;
    let mut buf = vec![0; leitor.output_buffer_size()];
    let info = leitor.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());
    Icon::from_rgba(buf, info.width, info.height).ok()
}

fn instancia_unica() -> bool {
    unsafe {
        match CreateMutexW(None, true, w!("Local\\TweakCase.Instancia")) {
            Ok(h) => {
                if GetLastError() == ERROR_ALREADY_EXISTS {
                    MessageBoxW(
                        None,
                        w!("O TweakCase já está em execução. Procure o ícone na bandeja do sistema (perto do relógio)."),
                        w!("TweakCase"),
                        MB_OK | MB_ICONINFORMATION,
                    );
                    false
                } else {
                    let _ = h; // o mutex vale até o processo terminar
                    true
                }
            }
            Err(_) => true,
        }
    }
}

pub fn executar() {
    if !instancia_unica() {
        return;
    }
    let cfg = carregar_config();
    let event_loop = EventLoopBuilder::<Ev>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let comum = Arc::new(Comum {
        cfg: Mutex::new(cfg.clone()),
        ocupado: AtomicBool::new(false),
        pendente: Mutex::new(None),
        aviso: toast::iniciar(),
    });

    // Eventos de atalho, menu e bandeja chegam em outras threads e viram eventos do laço principal.
    let p = Mutex::new(proxy.clone());
    GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
        if e.state == HotKeyState::Pressed {
            if let Ok(p) = p.lock() {
                let _ = p.send_event(Ev::Hotkey(e.id));
            }
        }
    }));
    let p = Mutex::new(proxy.clone());
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        if let Ok(p) = p.lock() {
            let _ = p.send_event(Ev::Menu(e.id.0.clone()));
        }
    }));
    let p = Mutex::new(proxy.clone());
    TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
        if matches!(e, TrayIconEvent::DoubleClick { .. }) {
            if let Ok(p) = p.lock() {
                let _ = p.send_event(Ev::AbrirConfig);
            }
        }
    }));

    let item_paleta = MenuItem::with_id("paleta", format!("Paleta: {}", bonito(&cfg.paleta)), false, None);
    let item_atalhos = MenuItem::with_id("atalhos", "Atalhos: verificando…", false, None);
    let item_config = MenuItem::with_id("config", "Configurações…", true, None);
    let item_iniciar = CheckMenuItem::with_id("iniciar", "Iniciar com o sistema", true, autostart::ativo(), None);
    let item_atualizar = MenuItem::with_id("atualizar", "Verificar atualizações…", true, None);
    let item_sair = MenuItem::with_id("sair", "Sair", true, None);
    let menu = Menu::new();
    let _ = menu.append_items(&[&item_paleta, &item_atalhos, &item_config, &item_atualizar, &PredefinedMenuItem::separator(), &item_iniciar, &item_sair]);
    let mut tb = TrayIconBuilder::new().with_tooltip("TweakCase").with_menu(Box::new(menu));
    if let Some(i) = icone() {
        tb = tb.with_icon(i);
    }
    let tray = tb.build().ok();

    let atalhos = match Atalhos::new() {
        Ok(a) => a,
        Err(e) => {
            comum.aviso.mostrar(&format!("Falha ao iniciar atalhos: {e}"), 6000);
            std::thread::sleep(std::time::Duration::from_secs(6));
            return;
        }
    };
    let mut app = App {
        comum,
        proxy: proxy.clone(),
        atalhos,
        paleta: None,
        paleta_carregada: false,
        paleta_focada: false,
        trecho_pendente: None,
        config: None,
        config_focada: false,
        tray,
        item_paleta,
        item_atalhos,
        item_iniciar,
        verificando: Arc::new(AtomicBool::new(false)),
    };
    let falhas = app.reativar_atalhos();
    app.falhas_aviso(&falhas);
    if std::env::args().any(|a| a == "--configuracoes") {
        let _ = proxy.send_event(Ev::AbrirConfig);
    }

    event_loop.run(move |evento, alvo, fluxo| {
        *fluxo = ControlFlow::Wait;
        match evento {
            Event::UserEvent(ev) => match ev {
                Ev::Hotkey(id) => {
                    if let Some(acao) = app.atalhos.disparou(id) {
                        iniciar_acao(app.comum.clone(), app.proxy.clone(), acao);
                    }
                }
                Ev::Paleta(trecho) => app.mostrar_paleta(alvo, trecho),
                Ev::AbrirConfig => app.abrir_config(alvo),
                Ev::Ipc(origem, corpo) => app.ipc(origem, &corpo),
                Ev::Atualizacao(id, r) => app.resultado_atualizacao(id, r),
                Ev::Menu(id) => match id.as_str() {
                    "config" => app.abrir_config(alvo),
                    "atualizar" => {
                        if app.iniciar_verificacao(0) {
                            app.comum.aviso.mostrar("Verificando atualizações…", 2000);
                        }
                    }
                    "iniciar" => autostart::definir(app.item_iniciar.is_checked()),
                    "sair" => {
                        app.tray.take(); // remove o ícone da bandeja
                        *fluxo = ControlFlow::Exit;
                    }
                    _ => {}
                },
            },
            Event::WindowEvent { window_id, event, .. } => {
                let eh_paleta = app.paleta.as_ref().is_some_and(|t| t.janela.id() == window_id);
                let eh_config = app.config.as_ref().is_some_and(|t| t.janela.id() == window_id);
                match event {
                    WindowEvent::Focused(true) if eh_paleta => app.paleta_focada = true,
                    WindowEvent::Focused(false) if eh_paleta && app.paleta_focada => {
                        app.esconder_paleta();
                        cancelar_paleta(&app.comum);
                    }
                    // Com a janela de configurações em foco, os atalhos globais ficam suspensos
                    // para que ela consiga gravar combinações de teclas.
                    WindowEvent::Focused(true) if eh_config => {
                        app.config_focada = true;
                        app.atalhos.suspender();
                    }
                    WindowEvent::Focused(false) if eh_config => {
                        app.config_focada = false;
                        let f = app.reativar_atalhos();
                        app.falhas_aviso(&f);
                    }
                    WindowEvent::CloseRequested if eh_config => app.fechar_config(),
                    WindowEvent::CloseRequested if eh_paleta => {
                        app.esconder_paleta();
                        cancelar_paleta(&app.comum);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    });
}

/// Abre um endereço do projeto no navegador padrão. Endereços fora do repositório são ignorados.
fn abrir_no_navegador(url: &str) {
    if !tweakcase::sobre::url_permitida(url) {
        return;
    }
    let url = windows::core::HSTRING::from(url);
    unsafe {
        ShellExecuteW(None, w!("open"), &url, None, None, SW_SHOWNORMAL);
    }
}
