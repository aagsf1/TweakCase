//! Capturar a seleção, converter e colar de volta.
use super::{clip, keys};
use tweakcase::config::Config;
use tweakcase::{convert, html};
use std::thread::sleep;
use std::time::Duration;

pub struct Captura {
    pub anterior: clip::Conteudo,
    pub texto: String,
    /// Documento HTML (sem o cabeçalho CF_HTML), quando o programa de origem forneceu.
    pub html: Option<String>,
}

struct Tempos {
    antes: u64,
    espera: u64,
    colar: u64,
    restaurar: u64,
}

fn tempos(cfg: &Config) -> Tempos {
    if cfg.metodo_alternativo {
        Tempos { antes: 300, espera: 1500, colar: 250, restaurar: 700 }
    } else {
        Tempos { antes: 60, espera: 600, colar: 60, restaurar: 250 }
    }
}

fn ms(n: u64) {
    sleep(Duration::from_millis(n));
}

/// Copia a seleção atual do programa em foco.
pub fn capturar(cfg: &Config) -> Result<Captura, String> {
    let t = tempos(cfg);
    let anterior = clip::ler();
    clip::limpar()?;
    ms(t.antes);
    keys::copiar()?;
    let mut texto = String::new();
    for _ in 0..(t.espera / 40).max(1) {
        ms(40);
        texto = clip::ler_texto();
        if !texto.is_empty() {
            break;
        }
    }
    let html = if texto.is_empty() { None } else { clip::ler_html().and_then(|b| html::cf_html_extrair(&b)) };
    Ok(Captura { anterior, texto, html })
}

/// Converte, cola no lugar da seleção e restaura a área de transferência.
pub fn colar(cfg: &Config, cap: &Captura, modo: &str) -> Result<(), String> {
    let t = tempos(cfg);
    let o = cfg.opcoes();
    let texto = convert::convert(&cap.texto, modo, &o)?;
    let cf = cap
        .html
        .as_deref()
        .and_then(|h| html::converter_cf_html(h, modo, &o))
        .map(|d| html::cf_html_montar(&d));
    clip::escrever(&texto, cf.as_deref())?;
    ms(t.colar);
    keys::colar()?;
    ms(t.restaurar);
    clip::restaurar(&cap.anterior);
    Ok(())
}

/// Modos que só informam (contar palavras): não alteram o texto.
pub fn informar(cfg: &Config, cap: &Captura, modo: &str) -> Result<String, String> {
    clip::restaurar(&cap.anterior);
    convert::convert(&cap.texto, modo, &cfg.opcoes())
}
