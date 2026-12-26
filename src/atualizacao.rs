//! Aviso de versão nova: lógica pura (sem rede), para poder ser testada em qualquer sistema.
//!
//! A consulta em si fica em `app/rede.rs` e só acontece quando o usuário pede ("Verificar atualizações").
//! Este módulo lê a resposta da API de releases do GitHub e decide se há versão mais nova. O endereço da
//! página de download é montado aqui, a partir da versão validada; nada que vem da rede vira endereço.
use crate::sobre::{SITE, VERSAO};
use serde_json::Value;

/// Servidor e caminho da consulta (release mais recente, sem rascunhos nem pré-lançamentos).
pub const SERVIDOR: &str = "api.github.com";
pub const CAMINHO: &str = "/repos/aagsf1/tweakcase/releases/latest";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resultado {
    /// A versão em uso é a mais recente (ou mais nova que a publicada).
    Atualizado { atual: String },
    /// Há versão mais nova publicada.
    Nova { versao: String, atual: String, url: String },
}

/// "0.6.2" ou "v0.6.2" → (0, 6, 2). Só aceita três números; qualquer outra forma é rejeitada.
pub fn versao_numerica(s: &str) -> Option<(u32, u32, u32)> {
    let s = s.strip_prefix('v').unwrap_or(s);
    let mut it = s.split('.');
    let mut n = || -> Option<u32> {
        let p = it.next()?;
        if p.is_empty() || p.len() > 6 || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        p.parse().ok()
    };
    let r = (n()?, n()?, n()?);
    if it.next().is_some() {
        return None;
    }
    Some(r)
}

/// `nova` é estritamente mais recente que `atual`? Versões inválidas nunca contam como mais novas.
pub fn eh_mais_nova(nova: &str, atual: &str) -> bool {
    match (versao_numerica(nova), versao_numerica(atual)) {
        (Some(n), Some(a)) => n > a,
        _ => false,
    }
}

/// Lê a resposta JSON de `releases/latest` e compara com a versão em uso.
pub fn analisar(json: &str) -> Result<Resultado, String> {
    analisar_com(json, VERSAO)
}

pub fn analisar_com(json: &str, atual: &str) -> Result<Resultado, String> {
    let v: Value = serde_json::from_str(json).map_err(|_| "resposta inesperada do GitHub".to_string())?;
    let atual_s = atual.to_string();
    if v["draft"].as_bool() == Some(true) || v["prerelease"].as_bool() == Some(true) {
        return Ok(Resultado::Atualizado { atual: atual_s });
    }
    let tag = v["tag_name"].as_str().ok_or_else(|| "resposta do GitHub sem número de versão".to_string())?;
    let nova = versao_numerica(tag).ok_or_else(|| "número de versão inválido na resposta do GitHub".to_string())?;
    let nova_s = format!("{}.{}.{}", nova.0, nova.1, nova.2);
    if eh_mais_nova(&nova_s, atual) {
        let url = format!("{SITE}/releases/tag/v{nova_s}");
        Ok(Resultado::Nova { versao: nova_s, atual: atual_s, url })
    } else {
        Ok(Resultado::Atualizado { atual: atual_s })
    }
}
