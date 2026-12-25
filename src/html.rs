//! Converte a caixa do texto de um trecho HTML preservando as marcações (negrito, links...),
//! e lê/monta o formato "HTML Format" (CF_HTML) da área de transferência do Windows.
use crate::convert::{convert, Opcoes};
use fancy_regex::Regex;
use std::sync::LazyLock;

/// Só modos que preservam o comprimento do texto, para devolver cada pedaço ao seu lugar.
const MODOS_SEGUROS: &[&str] = &[
    "upper", "lower", "title", "sentence", "invert", "alternate", "noaccent", "accents", "super", "sub", "normal",
];
const BLOCO: &[&str] = &[
    "p", "div", "br", "li", "tr", "td", "th", "ul", "ol", "table", "blockquote", "pre", "section", "article", "h1",
    "h2", "h3", "h4", "h5", "h6",
];
const IGNORADOS: &[&str] = &["script", "style", "title", "head"];

static TAGS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<!--[\s\S]*?-->|<[^>]*>").unwrap());
static NOME_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^<\s*(/?)\s*([a-z][a-z0-9]*)").unwrap());
/// Identificador que o Google Docs põe no HTML que copia (`id="docs-internal-guid-..."`). Ao colar, o Docs
/// reconhece o identificador e pode usar a cópia interna dele, ignorando o HTML convertido.
static GUID_DOCS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)\s+id\s*=\s*(?:"docs-internal-guid-[^"]*"|'docs-internal-guid-[^']*')"#).unwrap());

/// Remove o identificador interno do Google Docs (veja `GUID_DOCS`).
pub fn sem_guid_docs(html: &str) -> String {
    GUID_DOCS.replace_all(html, "").into_owned()
}

static ENTIDADE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)&(#x[0-9a-f]+|#\d+|[a-z][a-z0-9]*);").unwrap());

fn entidade_nome(e: &str) -> Option<&'static str> {
    Some(match e.to_ascii_lowercase().as_str() {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        "nbsp" => "\u{a0}",
        "copy" => "©",
        "reg" => "®",
        "ndash" => "–",
        "mdash" => "—",
        "hellip" => "…",
        "laquo" => "«",
        "raquo" => "»",
        _ => return None,
    })
}

/// Devolve None se houver entidade desconhecida (melhor não arriscar).
fn decodifica(s: &str) -> Option<String> {
    let mut saida = String::with_capacity(s.len());
    let mut fim = 0;
    for m in ENTIDADE.captures_iter(s).flatten() {
        let tudo = m.get(0).unwrap();
        saida.push_str(&s[fim..tudo.start()]);
        let e = &m[1];
        if let Some(num) = e.strip_prefix('#') {
            let n = if let Some(h) = num.strip_prefix(['x', 'X']) {
                u32::from_str_radix(h, 16).ok()
            } else {
                num.parse::<u32>().ok()
            };
            saida.push(char::from_u32(n?)?);
        } else {
            saida.push_str(entidade_nome(e)?);
        }
        fim = tudo.end();
    }
    saida.push_str(&s[fim..]);
    Some(saida)
}

fn codifica(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('\u{a0}', "&nbsp;")
}

enum Seg {
    Sep,
    Tag(String),
    Txt(String),
}

/// Devolve o HTML convertido, ou None se não der para converter com segurança
/// (nesse caso quem chama usa só o texto simples).
pub fn converter_html(html: &str, modo: &str, o: &Opcoes) -> Option<String> {
    if !MODOS_SEGUROS.contains(&modo) {
        return None;
    }
    let mut segs: Vec<Seg> = Vec::new();
    let mut ignora: i32 = 0;
    let mut fim = 0;
    let texto = |s: &str, ignora: i32, segs: &mut Vec<Seg>| -> Option<()> {
        if s.is_empty() {
            return Some(());
        }
        if ignora > 0 {
            segs.push(Seg::Tag(s.to_string()));
        } else {
            segs.push(Seg::Txt(decodifica(s)?));
        }
        Some(())
    };
    for m in TAGS.find_iter(html).flatten() {
        texto(&html[fim..m.start()], ignora, &mut segs)?;
        let tag = m.as_str();
        if let Ok(Some(c)) = NOME_TAG.captures(tag) {
            let nome = c[2].to_ascii_lowercase();
            let fecha = !c[1].is_empty();
            if IGNORADOS.contains(&nome.as_str()) {
                ignora = (ignora + if fecha { -1 } else { 1 }).max(0);
            }
            if BLOCO.contains(&nome.as_str()) {
                segs.push(Seg::Sep);
            }
        }
        segs.push(Seg::Tag(tag.to_string()));
        fim = m.end();
    }
    texto(&html[fim..], ignora, &mut segs)?;

    let cheio: String = segs
        .iter()
        .map(|s| match s {
            Seg::Sep => "\n",
            Seg::Tag(_) => "",
            Seg::Txt(t) => t.as_str(),
        })
        .collect();
    if !cheio.chars().any(|c| c.is_alphabetic()) {
        return None;
    }
    let res: Vec<char> = convert(&cheio, modo, o).ok()?.chars().collect();
    if res.len() != cheio.chars().count() {
        return None;
    }
    let mut pos = 0;
    let mut saida = String::with_capacity(html.len());
    for s in &segs {
        match s {
            Seg::Sep => pos += 1,
            Seg::Tag(t) => saida.push_str(t),
            Seg::Txt(t) => {
                let n = t.chars().count();
                let pedaco: String = res[pos..pos + n].iter().collect();
                pos += n;
                saida.push_str(&codifica(&pedaco));
            }
        }
    }
    Some(sem_guid_docs(&saida))
}

// ---- CF_HTML --------------------------------------------------------------------------------
const INI: &str = "<!--StartFragment-->";
const FIM: &str = "<!--EndFragment-->";

fn numero_cabecalho(cab: &str, chave: &str) -> Option<usize> {
    let i = cab.find(chave)? + chave.len();
    let n: String = cab[i..].chars().take_while(|c| c.is_ascii_digit()).collect();
    n.parse().ok()
}

/// Extrai o documento HTML (sem o cabeçalho de deslocamentos) de um CF_HTML.
pub fn cf_html_extrair(bytes: &[u8]) -> Option<String> {
    let bytes = match bytes.iter().position(|&b| b == 0) {
        Some(p) => &bytes[..p],
        None => bytes,
    };
    let todo = String::from_utf8_lossy(bytes).into_owned();
    let cab_fim = todo.find("<").unwrap_or(0);
    let cab = &todo[..cab_fim.min(todo.len())];
    if let (Some(ini), Some(fim)) = (numero_cabecalho(cab, "StartHTML:"), numero_cabecalho(cab, "EndHTML:")) {
        if ini < fim && fim <= bytes.len() {
            return Some(String::from_utf8_lossy(&bytes[ini..fim]).into_owned());
        }
    }
    let t = &todo[cab_fim..];
    if t.is_empty() { None } else { Some(t.to_string()) }
}

/// Monta um CF_HTML (UTF-8) a partir de um documento HTML. Sem marcadores de fragmento,
/// o documento inteiro é embrulhado como fragmento.
pub fn cf_html_montar(html: &str) -> Vec<u8> {
    let doc = if html.contains(INI) && html.contains(FIM) {
        html.to_string()
    } else {
        format!("<html><body>{INI}{html}{FIM}</body></html>")
    };
    let molde = |a: usize, b: usize, c: usize, d: usize| {
        format!("Version:0.9\r\nStartHTML:{a:010}\r\nEndHTML:{b:010}\r\nStartFragment:{c:010}\r\nEndFragment:{d:010}\r\n")
    };
    let tam = molde(0, 0, 0, 0).len();
    let ini_frag = doc.find(INI).unwrap() + INI.len();
    let fim_frag = doc.find(FIM).unwrap();
    let cab = molde(tam, tam + doc.len(), tam + ini_frag, tam + fim_frag);
    let mut v = cab.into_bytes();
    v.extend_from_slice(doc.as_bytes());
    v
}

/// Converte só o trecho entre os marcadores de fragmento, preservando cabeçalho, estilos etc.
/// Devolve o documento HTML convertido (sem cabeçalho CF_HTML) ou None.
pub fn converter_cf_html(documento: &str, modo: &str, o: &Opcoes) -> Option<String> {
    match (documento.find(INI), documento.find(FIM)) {
        (Some(i), Some(f)) if i + INI.len() <= f => {
            let ini = i + INI.len();
            let novo = converter_html(&documento[ini..f], modo, o)?;
            Some(format!("{}{}{}", &documento[..ini], novo, &documento[f..]))
        }
        _ => converter_html(documento, modo, o),
    }
}
