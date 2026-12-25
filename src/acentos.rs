//! Correção de acentuação para o português do Brasil.
//!
//! Recoloca acentos em palavras digitadas sem eles (voce → você, informacao → informação), usando uma lista
//! de palavras embutida (`data/acentos-ptbr.txt`, derivada do dicionário VERO do LibreOffice).
//!
//! Também corrige acento no lugar errado ou incompleto (basíca → básica, informaçao → informação), desde que a
//! forma sem acento tenha uma única correção na lista.
//!
//! Limites, de propósito: só troca a palavra quando a forma sem acento tem **uma** correção possível e não é,
//! ela mesma, uma palavra comum. Ficam de fora os casos que dependem do contexto: esta/está, pode/pôde,
//! tem/têm, para/pará, e/é, a/à (crase), pais/país. Nomes próprios e palavras fora da lista ficam como estão.
use std::collections::HashMap;
use std::sync::LazyLock;
use unicode_normalization::UnicodeNormalization;

const LISTA: &str = include_str!("../data/acentos-ptbr.txt");

fn eh_marca(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036F)
}

/// Remove acentos de uma palavra (minúscula) para formar a chave de busca.
fn chave(p: &str) -> String {
    p.nfd().filter(|c| !eh_marca(*c)).nfc().collect()
}

static TABELA: LazyLock<HashMap<String, &'static str>> = LazyLock::new(|| {
    LISTA
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|w| (chave(w), w))
        .collect()
});

/// Quantidade de palavras conhecidas (para diagnóstico e testes).
pub fn total_palavras() -> usize {
    TABELA.len()
}

#[derive(PartialEq)]
enum Caixa {
    Minuscula,
    Inicial,
    Maiuscula,
    Outra,
}

fn caixa(p: &str) -> Caixa {
    let letras: Vec<char> = p.chars().collect();
    if letras.iter().all(|c| !c.is_uppercase()) {
        Caixa::Minuscula
    } else if letras.iter().all(|c| !c.is_lowercase()) {
        Caixa::Maiuscula
    } else if letras[0].is_uppercase() && letras[1..].iter().all(|c| !c.is_uppercase()) {
        Caixa::Inicial
    } else {
        Caixa::Outra
    }
}

fn aplicar_caixa(forma: &str, c: &Caixa) -> String {
    match c {
        Caixa::Minuscula | Caixa::Outra => forma.to_string(),
        Caixa::Maiuscula => forma.to_uppercase(),
        Caixa::Inicial => {
            let mut it = forma.chars();
            match it.next() {
                Some(p) => p.to_uppercase().chain(it).collect(),
                None => String::new(),
            }
        }
    }
}

/// Corrige uma palavra isolada; devolve `None` se não há o que corrigir.
fn corrigir_palavra(p: &str) -> Option<String> {
    let c = caixa(p);
    if c == Caixa::Outra {
        return None; // iPhone, McDonald, etc.
    }
    // Siglas curtas em maiúsculas (SA, PA, CA) quase nunca são a palavra comum.
    if c == Caixa::Maiuscula && p.chars().count() < 3 {
        return None;
    }
    let baixa = p.to_lowercase();
    // A busca ignora os acentos que a palavra já tem: assim "basíca" e "informaçao" também são corrigidas.
    let certa = TABELA.get(chave(&baixa).as_str())?;
    if *certa == baixa {
        return None;
    }
    Some(aplicar_caixa(certa, &c))
}

/// Trechos que não devem ser tocados: endereços, e-mails, caminhos de arquivo e identificadores de código.
fn trecho_protegido(t: &str) -> bool {
    t.contains('@') || t.contains("://") || t.contains("www.") || t.contains('\\') || t.contains('_')
}

/// Corrige a acentuação do texto, preservando espaços, pontuação e quebras de linha.
pub fn corrigir(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut resto = texto;
    while !resto.is_empty() {
        // separa um trecho "colado" (sem espaço) ou um bloco de espaços
        let esp = resto.chars().next().is_some_and(char::is_whitespace);
        let fim = resto.find(|c: char| c.is_whitespace() != esp).unwrap_or(resto.len());
        let (trecho, depois) = resto.split_at(fim);
        resto = depois;
        if esp || trecho_protegido(trecho) {
            saida.push_str(trecho);
        } else {
            corrigir_trecho(trecho, &mut saida);
        }
    }
    saida
}

fn corrigir_trecho(t: &str, saida: &mut String) {
    let mut palavra = String::new();
    let mut anterior_digito = false;
    let chars: Vec<char> = t.chars().collect();
    let mut i = 0;
    while i <= chars.len() {
        let c = chars.get(i).copied();
        if let Some(ch) = c.filter(|ch| ch.is_alphabetic()) {
            palavra.push(ch);
        } else {
            if !palavra.is_empty() {
                let seguinte_digito = c.is_some_and(|ch| ch.is_ascii_digit());
                // não mexe em códigos como "x2", "v1a" ou "2o"
                if anterior_digito || seguinte_digito {
                    saida.push_str(&palavra);
                } else {
                    match corrigir_palavra(&palavra) {
                        Some(n) => saida.push_str(&n),
                        None => saida.push_str(&palavra),
                    }
                }
                palavra.clear();
            }
            if let Some(ch) = c {
                saida.push(ch);
                anterior_digito = ch.is_ascii_digit();
            }
        }
        if c.is_some_and(|ch| ch.is_alphabetic()) {
            anterior_digito = false;
        }
        i += 1;
    }
}
