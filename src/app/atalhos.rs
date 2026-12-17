//! Atalhos globais (RegisterHotKey, via crate global-hotkey).
use altercase::config::{analisar_atalho, Atalho, Config};
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::GlobalHotKeyManager;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub enum Acao {
    Paleta,
    Direto(String),
}

const LETRAS: [Code; 26] = [
    Code::KeyA, Code::KeyB, Code::KeyC, Code::KeyD, Code::KeyE, Code::KeyF, Code::KeyG, Code::KeyH, Code::KeyI,
    Code::KeyJ, Code::KeyK, Code::KeyL, Code::KeyM, Code::KeyN, Code::KeyO, Code::KeyP, Code::KeyQ, Code::KeyR,
    Code::KeyS, Code::KeyT, Code::KeyU, Code::KeyV, Code::KeyW, Code::KeyX, Code::KeyY, Code::KeyZ,
];
const DIGITOS: [Code; 10] = [
    Code::Digit0, Code::Digit1, Code::Digit2, Code::Digit3, Code::Digit4, Code::Digit5, Code::Digit6, Code::Digit7,
    Code::Digit8, Code::Digit9,
];
const TECLAS_F: [Code; 24] = [
    Code::F1, Code::F2, Code::F3, Code::F4, Code::F5, Code::F6, Code::F7, Code::F8, Code::F9, Code::F10, Code::F11,
    Code::F12, Code::F13, Code::F14, Code::F15, Code::F16, Code::F17, Code::F18, Code::F19, Code::F20, Code::F21,
    Code::F22, Code::F23, Code::F24,
];

fn codigo(t: &str) -> Option<Code> {
    if t.len() == 1 {
        let c = t.as_bytes()[0];
        return match c {
            b'a'..=b'z' => Some(LETRAS[(c - b'a') as usize]),
            b'0'..=b'9' => Some(DIGITOS[(c - b'0') as usize]),
            _ => None,
        };
    }
    if let Some(n) = t.strip_prefix('f').and_then(|n| n.parse::<usize>().ok()) {
        return TECLAS_F.get(n.checked_sub(1)?).copied();
    }
    Some(match t {
        "space" => Code::Space,
        "tab" => Code::Tab,
        "enter" => Code::Enter,
        "backspace" => Code::Backspace,
        "delete" => Code::Delete,
        "insert" => Code::Insert,
        "home" => Code::Home,
        "end" => Code::End,
        "pageup" => Code::PageUp,
        "pagedown" => Code::PageDown,
        "up" => Code::ArrowUp,
        "down" => Code::ArrowDown,
        "left" => Code::ArrowLeft,
        "right" => Code::ArrowRight,
        "escape" => Code::Escape,
        "plus" => Code::NumpadAdd,
        _ => return None,
    })
}

fn para_hotkey(a: &Atalho) -> Option<HotKey> {
    let mut m = Modifiers::empty();
    if a.ctrl { m |= Modifiers::CONTROL; }
    if a.alt { m |= Modifiers::ALT; }
    if a.shift { m |= Modifiers::SHIFT; }
    if a.super_ { m |= Modifiers::SUPER; }
    Some(HotKey::new(Some(m), codigo(&a.tecla)?))
}

pub struct Atalhos {
    gerente: GlobalHotKeyManager,
    ativos: Vec<HotKey>,
    mapa: HashMap<u32, Acao>,
}

impl Atalhos {
    pub fn new() -> Result<Self, String> {
        let gerente = GlobalHotKeyManager::new().map_err(|e| e.to_string())?;
        Ok(Atalhos { gerente, ativos: Vec::new(), mapa: HashMap::new() })
    }

    pub fn acao(&self, id: u32) -> Option<Acao> {
        self.mapa.get(&id).cloned()
    }

    /// Cancela todos os registros (usado enquanto a janela de configurações grava combinações).
    pub fn suspender(&mut self) {
        let _ = self.gerente.unregister_all(&self.ativos);
        self.ativos.clear();
        self.mapa.clear();
    }

    /// Registra os atalhos da configuração. Devolve os que não foi possível registrar
    /// (normalmente porque outro programa já os usa).
    pub fn registrar(&mut self, cfg: &Config) -> Vec<String> {
        self.suspender();
        let mut falhas = Vec::new();
        let mut itens: Vec<(String, Acao)> = vec![(cfg.paleta.clone(), Acao::Paleta)];
        for (modo, acc) in &cfg.diretos {
            if let Some(acc) = acc {
                itens.push((acc.clone(), Acao::Direto(modo.clone())));
            }
        }
        for (acc, acao) in itens {
            let hk = analisar_atalho(&acc).ok().and_then(|a| para_hotkey(&a));
            match hk {
                Some(hk) if self.gerente.register(hk).is_ok() => {
                    self.mapa.insert(hk.id(), acao);
                    self.ativos.push(hk);
                }
                _ => falhas.push(acc),
            }
        }
        falhas
    }
}
