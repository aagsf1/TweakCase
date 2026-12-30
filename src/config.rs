//! Configuração do TweakCase: valores padrão, normalização e validação.
use crate::convert::{Opcoes, MODOS};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Config {
    pub paleta: String,
    /// id do modo -> atalho (None desativa).
    pub diretos: BTreeMap<String, Option<String>>,
    pub indicador: bool,
    #[serde(rename = "metodoAlternativo")]
    pub metodo_alternativo: bool,
    #[serde(rename = "manterSiglas")]
    pub manter_siglas: bool,
    pub palavras: Vec<String>,
    #[serde(rename = "pontuacaoAutomatica")]
    pub pontuacao_automatica: bool,
}

impl Default for Config {
    fn default() -> Self {
        let d = [
            ("upper", "CommandOrControl+Alt+U"),
            ("lower", "CommandOrControl+Alt+L"),
            ("title", "CommandOrControl+Alt+T"),
            ("sentence", "CommandOrControl+Alt+S"),
            ("invert", "CommandOrControl+Alt+I"),
            ("count", "CommandOrControl+Alt+W"),
            ("snake", "CommandOrControl+Alt+C"),
            ("kebab", "CommandOrControl+Alt+K"),
            ("noaccent", "CommandOrControl+Alt+A"),
            ("spaces", "CommandOrControl+Alt+Space"),
            ("punct", "CommandOrControl+Shift+C"),
            ("accents", "CommandOrControl+Shift+A"),
        ];
        Config {
            paleta: "CommandOrControl+Shift+P".into(),
            diretos: d.iter().map(|(k, v)| (k.to_string(), Some(v.to_string()))).collect(),
            indicador: true,
            metodo_alternativo: false,
            manter_siglas: true,
            palavras: Vec::new(),
            pontuacao_automatica: false,
        }
    }
}

impl Config {
    pub fn opcoes(&self) -> Opcoes {
        Opcoes { siglas: self.manter_siglas, palavras: self.palavras.clone(), pontuacao: self.pontuacao_automatica }
    }
}

/// Aceita qualquer JSON (do config.json ou da janela) e devolve uma configuração íntegra.
pub fn normalizar(entrada: &Value) -> Config {
    let mut cfg = Config::default();
    let Some(u) = entrada.as_object() else { return cfg };
    if let Some(p) = u.get("paleta").and_then(Value::as_str) {
        if !p.trim().is_empty() {
            cfg.paleta = p.trim().to_string();
        }
    }
    if let Some(d) = u.get("diretos").and_then(Value::as_object) {
        for (id, v) in d {
            if !MODOS.iter().any(|m| m.id == id) {
                continue;
            }
            match v {
                Value::Null => {
                    cfg.diretos.insert(id.clone(), None);
                }
                Value::String(s) if s.trim().is_empty() => {
                    cfg.diretos.insert(id.clone(), None);
                }
                Value::String(s) => {
                    cfg.diretos.insert(id.clone(), Some(s.trim().to_string()));
                }
                _ => {}
            }
        }
    }
    let bool_de = |k: &str, destino: &mut bool| {
        if let Some(b) = u.get(k).and_then(Value::as_bool) {
            *destino = b;
        }
    };
    bool_de("indicador", &mut cfg.indicador);
    bool_de("metodoAlternativo", &mut cfg.metodo_alternativo);
    bool_de("manterSiglas", &mut cfg.manter_siglas);
    bool_de("pontuacaoAutomatica", &mut cfg.pontuacao_automatica);
    if let Some(lista) = u.get("palavras").and_then(Value::as_array) {
        let mut vistos = std::collections::HashSet::new();
        cfg.palavras = lista
            .iter()
            .map(|v| match v {
                Value::String(s) => s.trim().to_string(),
                outro => outro.to_string().trim().to_string(),
            })
            .filter(|s| !s.is_empty() && s.chars().count() <= 100 && vistos.insert(s.to_lowercase()))
            .take(500)
            .collect();
    }
    cfg
}

/// Atalho já decomposto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Atalho {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub super_: bool,
    /// Em minúsculas e canônica: "a", "7", "f5", "space", "up"...
    pub tecla: String,
}

impl Atalho {
    fn chave(&self) -> String {
        let mut m = Vec::new();
        if self.alt { m.push("alt"); }
        if self.ctrl { m.push("ctrl"); }
        if self.shift { m.push("shift"); }
        if self.super_ { m.push("super"); }
        format!("{}+{}", m.join("+"), self.tecla)
    }
}

const NOMES: &[&str] = &[
    "space", "tab", "enter", "return", "backspace", "delete", "insert", "home", "end", "pageup", "pagedown", "up",
    "down", "left", "right", "escape", "esc", "plus",
];

/// Decompõe e valida um atalho no formato "CommandOrControl+Alt+U".
pub fn analisar_atalho(acc: &str) -> Result<Atalho, String> {
    if acc.trim().is_empty() {
        return Err("atalho vazio".into());
    }
    let partes: Vec<&str> = acc.split('+').map(str::trim).collect();
    if partes.iter().any(|p| p.is_empty()) {
        return Err("formato inválido".into());
    }
    let (tecla, mods) = partes.split_last().unwrap();
    let mut a = Atalho { ctrl: false, alt: false, shift: false, super_: false, tecla: String::new() };
    for p in mods {
        match p.to_lowercase().as_str() {
            "commandorcontrol" | "cmdorctrl" | "control" | "ctrl" => a.ctrl = true,
            "alt" | "option" => a.alt = true,
            "shift" => a.shift = true,
            "super" | "meta" | "command" | "cmd" | "win" | "windows" => a.super_ = true,
            _ => return Err(format!("modificador desconhecido: {p}")),
        }
    }
    let t = tecla.to_lowercase();
    let eh_f = t.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()).is_some_and(|n| (1..=24).contains(&n));
    let ok = (t.chars().count() == 1 && t.chars().all(|c| c.is_ascii_alphanumeric())) || eh_f || NOMES.contains(&t.as_str());
    if !ok {
        return Err(format!("tecla inválida: {tecla}"));
    }
    if !(a.ctrl || a.alt || a.super_) {
        return Err("inclua Ctrl, Alt ou a tecla Windows/Cmd".into());
    }
    a.tecla = match t.as_str() {
        "esc" => "escape".into(),
        "return" => "enter".into(),
        _ => t,
    };
    Ok(a)
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Problema {
    pub campo: String,
    pub erro: String,
}

/// Lista de problemas. Vazia = configuração válida.
pub fn validar(cfg: &Config) -> Vec<Problema> {
    let mut erros = Vec::new();
    let mut usados: BTreeMap<String, String> = BTreeMap::new();
    let mut confere = |campo: &str, acc: &str| match analisar_atalho(acc) {
        Err(e) => erros.push(Problema { campo: campo.into(), erro: e }),
        Ok(a) => {
            let k = a.chave();
            if let Some(outro) = usados.get(&k) {
                erros.push(Problema { campo: campo.into(), erro: format!("mesmo atalho de \"{outro}\"") });
            } else {
                usados.insert(k, campo.to_string());
            }
        }
    };
    confere("paleta", &cfg.paleta);
    for (id, acc) in &cfg.diretos {
        if let Some(a) = acc {
            confere(id, a);
        }
    }
    erros
}
