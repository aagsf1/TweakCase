//! Janelas em HTML (paleta e configurações) dentro do WebView2, com a mesma ponte `window.api`
//! que as telas usavam no Electron.
use std::path::PathBuf;
use tao::event_loop::{EventLoopProxy, EventLoopWindowTarget};
use tao::window::{Window, WindowBuilder};
use wry::{WebContext, WebView, WebViewBuilder};

pub const PALETA_HTML: &str = include_str!("../../palette.html");
pub const CONFIG_HTML: &str = include_str!("../../settings.html");

/// Define `window.api` e a ponte de respostas. Roda antes do script de cada página.
const PONTE: &str = r#"
(function () {
  let n = 0; const pend = {}; let selCb = null;
  const enviar = (o) => window.ipc.postMessage(JSON.stringify(o));
  const chamar = (t, extra) => new Promise((res) => { const id = ++n; pend[id] = res; enviar(Object.assign({ t, id }, extra || {})); });
  window.__resp = (id, v) => { const r = pend[id]; if (r) { delete pend[id]; r(v); } };
  window.__selecao = (t) => { if (selCb) selCb(t); };
  window.api = {
    modos: () => chamar('modos'),
    escolher: (modo) => enviar({ t: 'escolher', modo }),
    fechar: () => enviar({ t: 'fechar' }),
    abrir: (url) => enviar({ t: 'abrir', url }),
    atualizar: () => chamar('atualizar:verificar'),
    aoSelecionar: (fn) => { selCb = fn; },
    cfg: {
      ler: () => chamar('cfg:ler'),
      salvar: (cfg, iniciar) => chamar('cfg:salvar', { cfg, iniciar }),
      fechar: () => enviar({ t: 'cfg:fechar' }),
      diag: () => chamar('diag:ler'),
      testar: () => chamar('diag:testar'),
    },
  };
})();
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origem {
    Paleta,
    Config,
}

/// O WebView vem antes da janela nos campos: é descartado primeiro.
pub struct Tela {
    pub webview: WebView,
    pub janela: Window,
}

fn contexto() -> &'static mut WebContext {
    // Pasta de dados do WebView2 em %LOCALAPPDATA% (a pasta do programa pode não ser gravável).
    let dir: PathBuf = dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join("TweakCase").join("webview");
    Box::leak(Box::new(WebContext::new(Some(dir))))
}

pub fn criar<T: From<(Origem, String)> + Send + 'static>(
    alvo: &EventLoopWindowTarget<T>,
    proxy: EventLoopProxy<T>,
    origem: Origem,
    janela: WindowBuilder,
    html: &str,
) -> Result<Tela, String> {
    let janela = janela.build(alvo).map_err(|e| e.to_string())?;
    let webview = WebViewBuilder::new_with_web_context(contexto())
        .with_initialization_script(PONTE)
        .with_html(html)
        .with_ipc_handler(move |req| {
            let _ = proxy.send_event(T::from((origem, req.body().clone())));
        })
        .build(&janela)
        .map_err(|e| format!("não foi possível abrir o WebView2: {e}"))?;
    Ok(Tela { webview, janela })
}
