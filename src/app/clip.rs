//! Área de transferência do Windows: texto (CF_UNICODETEXT) e HTML ("HTML Format").
use clipboard_win::{formats, raw, Clipboard};
use std::sync::OnceLock;

const TENTATIVAS: usize = 10;

fn formato_html() -> Option<u32> {
    static F: OnceLock<Option<u32>> = OnceLock::new();
    *F.get_or_init(|| raw::register_format("HTML Format").map(|n| n.get()))
}

/// O que estava na área de transferência (texto e HTML; outros formatos não são guardados).
#[derive(Clone, Default)]
pub struct Conteudo {
    pub texto: Option<String>,
    pub html: Option<Vec<u8>>,
}

fn texto_aberto() -> Option<String> {
    if !raw::is_format_avail(formats::CF_UNICODETEXT) {
        return None;
    }
    let mut v = Vec::new();
    raw::get_string(&mut v).ok()?;
    let s = String::from_utf8_lossy(&v).into_owned();
    Some(s.trim_end_matches('\0').to_string())
}

fn html_aberto() -> Option<Vec<u8>> {
    let f = formato_html()?;
    if !raw::is_format_avail(f) {
        return None;
    }
    let mut v = Vec::new();
    raw::get_vec(f, &mut v).ok()?;
    Some(v)
}

pub fn ler() -> Conteudo {
    match Clipboard::new_attempts(TENTATIVAS) {
        Ok(_g) => Conteudo { texto: texto_aberto(), html: html_aberto() },
        Err(_) => Conteudo::default(),
    }
}

pub fn ler_texto() -> String {
    match Clipboard::new_attempts(TENTATIVAS) {
        Ok(_g) => texto_aberto().unwrap_or_default(),
        Err(_) => String::new(),
    }
}

pub fn ler_html() -> Option<Vec<u8>> {
    let _g = Clipboard::new_attempts(TENTATIVAS).ok()?;
    html_aberto()
}

pub fn limpar() -> Result<(), String> {
    let _g = Clipboard::new_attempts(TENTATIVAS).map_err(|e| format!("área de transferência ocupada ({e})"))?;
    raw::empty().map_err(|e| e.to_string())
}

/// Substitui o conteúdo por texto e, opcionalmente, HTML (já no formato CF_HTML).
pub fn escrever(texto: &str, html: Option<&[u8]>) -> Result<(), String> {
    let _g = Clipboard::new_attempts(TENTATIVAS).map_err(|e| format!("área de transferência ocupada ({e})"))?;
    raw::empty().map_err(|e| e.to_string())?;
    raw::set_string_with(texto, clipboard_win::options::NoClear).map_err(|e| e.to_string())?;
    if let (Some(h), Some(f)) = (html, formato_html()) {
        // O texto simples já está na área de transferência; se o HTML falhar, segue só com ele.
        let _ = raw::set_without_clear(f, h);
    }
    Ok(())
}

pub fn restaurar(c: &Conteudo) {
    match (&c.texto, &c.html) {
        (None, None) => {
            let _ = limpar();
        }
        (t, h) => {
            let _ = escrever(t.as_deref().unwrap_or(""), h.as_deref());
        }
    }
}
