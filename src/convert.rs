//! Lógica pura de conversão de caixa.
use fancy_regex::{Captures, Regex};
use std::collections::HashMap;
use std::sync::LazyLock;
use unicode_general_category::{get_general_category as gc, GeneralCategory as G};
use unicode_normalization::UnicodeNormalization;

/// Palavras que ficam em minúscula no modo Título (português), exceto no início.
const PEQUENAS: &[&str] = &[
    "a", "o", "as", "os", "um", "uma", "ao", "aos", "à", "às", "de", "da", "do", "das", "dos", "em", "na", "no",
    "nas", "nos", "e", "ou", "para", "pra", "por", "pelo", "pela", "com", "sem", "sob", "sobre",
];

/// APA (inglês): artigos, conjunções e preposições de até 3 letras ficam minúsculos.
/// As palavras de `PEQUENAS` (português) também ficam minúsculas, para títulos que misturam os idiomas.
const APA_MENORES: &[&str] = &[
    "a", "an", "the", "and", "but", "or", "for", "nor", "as", "at", "by", "in", "of", "off", "on", "per", "to",
    "up", "via",
];

/// Opções que influenciam algumas conversões.
#[derive(Debug, Clone)]
pub struct Opcoes {
    /// Mantém SIGLAS (palavras todas em maiúsculas) em Título/Sentença/APA.
    pub siglas: bool,
    /// Palavras com capitalização própria (FedEx, TRT-16...).
    pub palavras: Vec<String>,
    /// Corrige a pontuação junto com Título/Sentença/APA.
    pub pontuacao: bool,
}

impl Default for Opcoes {
    fn default() -> Self {
        Opcoes { siglas: true, palavras: Vec::new(), pontuacao: false }
    }
}

pub struct Modo {
    pub id: &'static str,
    pub tecla: char,
    pub rotulo: &'static str,
    /// Explicação curta mostrada nas Configurações.
    pub descricao: &'static str,
    /// Modos "de ação" só informam (contar palavras) e não substituem o texto.
    pub acao: bool,
    f: fn(&str, &Opcoes) -> String,
}

fn rx(p: &str) -> Regex {
    Regex::new(p).expect("expressão regular inválida")
}

static WORD: LazyLock<Regex> = LazyLock::new(|| rx(r"\p{L}[\p{L}\p{M}'’]*"));
static SENTENCA: LazyLock<Regex> = LazyLock::new(|| rx(r"(^|[.!?…]\s+|\n\s*)(\p{L})"));
static ULTIMA: LazyLock<Regex> = LazyLock::new(|| rx(r"(\p{L}[\p{L}\p{M}'’]*)([^\p{L}]*)$"));
static APA_PRE: LazyLock<Regex> = LazyLock::new(|| rx(r"[:.?!—–]\s*$"));
static ESP_FIM: LazyLock<Regex> =
    LazyLock::new(|| rx(r"[ \t\u00a0]+(?=\r|\n|\u2028|\u2029|\z)"));
static ESP_MEIO: LazyLock<Regex> = LazyLock::new(|| rx(r"(?<=\S)[ \t\u00a0]{2,}(?=\S)"));
static URLS: LazyLock<Regex> = LazyLock::new(|| rx(r"(?i)https?://\S+|www\.\S+|\S+@\S+\.\S+"));
static P_ANTES: LazyLock<Regex> = LazyLock::new(|| rx(r"[ \t]+([,;:!?)\]])"));
static P_ABRE: LazyLock<Regex> = LazyLock::new(|| rx(r"([(\[])[ \t]+"));
static P_VIRG: LazyLock<Regex> = LazyLock::new(|| rx(r",{2,}"));
static P_PVIRG: LazyLock<Regex> = LazyLock::new(|| rx(r";{2,}"));
static P_INTER: LazyLock<Regex> = LazyLock::new(|| rx(r"([?!])\.(?!\.)"));
static P_VIRG_ESP: LazyLock<Regex> = LazyLock::new(|| rx(r"([,;])(?=\p{L})"));
static P_DOIS_PONTOS: LazyLock<Regex> = LazyLock::new(|| rx(r"(?<=\p{L}):(?=\p{L})"));
static PALAVRAS_SEP: LazyLock<Regex> = LazyLock::new(|| rx(r"[^\p{L}\p{N}]+"));
static CAMEL1: LazyLock<Regex> = LazyLock::new(|| rx(r"(\p{Ll}|\p{N})(\p{Lu})"));
static CAMEL2: LazyLock<Regex> = LazyLock::new(|| rx(r"(\p{Lu})(\p{Lu}\p{Ll})"));

// ---- Categorias Unicode ---------------------------------------------------------------
fn eh_ll(c: char) -> bool {
    gc(c) == G::LowercaseLetter
}
fn eh_lu(c: char) -> bool {
    gc(c) == G::UppercaseLetter
}
fn eh_letra(c: char) -> bool {
    matches!(
        gc(c),
        G::UppercaseLetter | G::LowercaseLetter | G::TitlecaseLetter | G::ModifierLetter | G::OtherLetter
    )
}
fn eh_marca(c: char) -> bool {
    matches!(gc(c), G::NonspacingMark | G::SpacingMark | G::EnclosingMark)
}

// ---- Auxiliares de caixa --------------------------------------------------------------
fn up(s: &str) -> String {
    s.to_uppercase()
}
fn low(s: &str) -> String {
    s.to_lowercase()
}
/// Primeira letra em maiúscula, o resto em minúscula.
fn cap(s: &str) -> String {
    let mut it = s.chars();
    match it.next() {
        Some(f) => up(&f.to_string()) + &low(it.as_str()),
        None => String::new(),
    }
}
fn eh_sigla(w: &str) -> bool {
    w.chars().count() >= 2 && w.chars().all(eh_lu)
}
/// Só trata como sigla se o texto também tiver minúsculas; um texto todo em
/// maiúsculas é convertido por inteiro (senão nada mudaria).
fn manter_siglas(t: &str, o: &Opcoes) -> bool {
    o.siglas && t.chars().any(eh_ll)
}
fn contem(lista: &[&str], w: &str) -> bool {
    lista.contains(&w)
}

/// Separa em palavras: quebra em não-letras/dígitos e em fronteiras camelCase.
fn palavras(t: &str) -> Vec<String> {
    let t = CAMEL1.replace_all(t, "$1 $2");
    let t = CAMEL2.replace_all(&t, "$1 $2");
    PALAVRAS_SEP.split(&t).filter_map(|r| r.ok()).filter(|s| !s.is_empty()).map(String::from).collect()
}

// ---- Conversões -------------------------------------------------------------------------
fn titulo(t: &str, o: &Opcoes) -> String {
    let manter = manter_siglas(t, o);
    let mut primeira = true;
    WORD.replace_all(t, |c: &Captures| {
        let w = &c[0];
        let r = if manter && eh_sigla(w) {
            w.to_string()
        } else {
            let l = low(w);
            if !primeira && contem(PEQUENAS, &l) { l } else { cap(&l) }
        };
        primeira = false;
        r
    })
    .into_owned()
}

fn apa(t: &str, o: &Opcoes) -> String {
    let manter = manter_siglas(t, o);
    let mut primeira = true;
    let r = WORD
        .replace_all(t, |c: &Captures| {
            let m = c.get(0).unwrap();
            let w = m.as_str();
            if manter && eh_sigla(w) {
                primeira = false;
                return w.to_string();
            }
            let l = low(w);
            let antes = &t[..m.start()];
            let apos_hifen = antes.ends_with('-');
            let ultimos: String = {
                let v: Vec<char> = antes.chars().rev().take(4).collect();
                v.into_iter().rev().collect()
            };
            let forca = primeira || apos_hifen || APA_PRE.is_match(&ultimos).unwrap_or(false);
            primeira = false;
            if !forca && (contem(APA_MENORES, &l) || contem(PEQUENAS, &l)) { l } else { cap(&l) }
        })
        .into_owned();
    // A última palavra também é capitalizada.
    ULTIMA
        .replace(&r, |c: &Captures| {
            let w = &c[1];
            let l = low(w);
            // Em português, preposição/artigo no fim continua minúsculo (a regra da última palavra é do inglês).
            let so_pt = contem(PEQUENAS, &l) && !contem(APA_MENORES, &l);
            let nova = if (manter && eh_sigla(w)) || so_pt {
                w.to_string()
            } else {
                let mut it = w.chars();
                let primeiro = it.next().unwrap();
                up(&primeiro.to_string()) + it.as_str()
            };
            format!("{}{}", nova, &c[2])
        })
        .into_owned()
}

fn sentenca(t: &str, o: &Opcoes) -> String {
    let manter = manter_siglas(t, o);
    let baixo = WORD
        .replace_all(t, |c: &Captures| if manter && eh_sigla(&c[0]) { c[0].to_string() } else { low(&c[0]) })
        .into_owned();
    SENTENCA.replace_all(&baixo, |c: &Captures| format!("{}{}", &c[1], up(&c[2]))).into_owned()
}

/// Palavras com capitalização própria (FedEx, TRT-16...). Usadas em Título/Sentença/APA.
fn aplicar_palavras(t: &str, lista: &[String]) -> String {
    let mut ps: Vec<&str> = lista.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    if ps.is_empty() {
        return t.to_string();
    }
    ps.sort_by_key(|s| std::cmp::Reverse(s.chars().count()));
    let alt: Vec<String> = ps.iter().map(|s| fancy_regex::escape(s).into_owned()).collect();
    let re = rx(&format!(r"(?i)(?<![\p{{L}}\p{{N}}_])({})(?![\p{{L}}\p{{N}}_])", alt.join("|")));
    re.replace_all(t, |c: &Captures| {
        let m = &c[0];
        let lm = low(m);
        ps.iter().find(|p| low(p) == lm).map(|p| p.to_string()).unwrap_or_else(|| m.to_string())
    })
    .into_owned()
}

fn inverter(t: &str) -> String {
    t.chars()
        .map(|c| {
            let s = c.to_string();
            let u = up(&s);
            if u == s { low(&s) } else { u }
        })
        .collect()
}

fn alternar(t: &str) -> String {
    let mut i = 0usize;
    t.chars()
        .map(|c| {
            if !eh_letra(c) {
                return c.to_string();
            }
            let s = c.to_string();
            let r = if i % 2 == 0 { low(&s) } else { up(&s) };
            i += 1;
            r
        })
        .collect()
}

fn sem_acentos(t: &str) -> String {
    t.nfd().filter(|c| !eh_marca(*c)).nfc().collect()
}

/// Espaços: remove sobras no fim da linha e espaços duplicados no meio (mantém recuo).
fn espacos(t: &str) -> String {
    let a = ESP_FIM.replace_all(t, "");
    ESP_MEIO.replace_all(&a, " ").into_owned()
}

fn corrige(s: &str) -> String {
    let s = P_ANTES.replace_all(s, "$1");
    let s = P_ABRE.replace_all(&s, "$1");
    let s = P_VIRG.replace_all(&s, ",");
    let s = P_PVIRG.replace_all(&s, ";");
    let s = P_INTER.replace_all(&s, "$1");
    let s = P_VIRG_ESP.replace_all(&s, "$1 ");
    P_DOIS_PONTOS.replace_all(&s, ": ").into_owned()
}

/// Pontuação do português. Conservadora: não mexe em URLs nem e-mails.
pub fn pontuacao(t: &str) -> String {
    let t = espacos(t);
    let mut saida = String::with_capacity(t.len());
    let mut fim = 0;
    for m in URLS.find_iter(&t).flatten() {
        saida.push_str(&corrige(&t[fim..m.start()]));
        saida.push_str(m.as_str());
        fim = m.end();
    }
    saida.push_str(&corrige(&t[fim..]));
    saida
}

// Sobrescrito e subscrito via caracteres Unicode (nem toda fonte tem todos).
const SUP_DE: &str = "0123456789+-=()abcdefghijklmnoprstuvwxyzABDEGHIJKLMNOPRTUVW";
const SUP_PARA: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁼⁽⁾ᵃᵇᶜᵈᵉᶠᵍʰⁱʲᵏˡᵐⁿᵒᵖʳˢᵗᵘᵛʷˣʸᶻᴬᴮᴰᴱᴳᴴᴵᴶᴷᴸᴹᴺᴼᴾᴿᵀᵁⱽᵂ";
const SUB_DE: &str = "0123456789+-=()aehijklmnoprstuvx";
const SUB_PARA: &str = "₀₁₂₃₄₅₆₇₈₉₊₋₌₍₎ₐₑₕᵢⱼₖₗₘₙₒₚᵣₛₜᵤᵥₓ";

fn mapa(de: &str, para: &str) -> Vec<(char, char)> {
    de.chars().zip(para.chars()).collect()
}
static MAP_SUP: LazyLock<HashMap<char, char>> = LazyLock::new(|| mapa(SUP_DE, SUP_PARA).into_iter().collect());
static MAP_SUB: LazyLock<HashMap<char, char>> = LazyLock::new(|| mapa(SUB_DE, SUB_PARA).into_iter().collect());
static MAP_NORMAL: LazyLock<HashMap<char, char>> = LazyLock::new(|| {
    mapa(SUP_DE, SUP_PARA).into_iter().chain(mapa(SUB_DE, SUB_PARA)).map(|(a, b)| (b, a)).collect()
});
fn traduz(t: &str, m: &HashMap<char, char>) -> String {
    t.chars().map(|c| *m.get(&c).unwrap_or(&c)).collect()
}

/// Resumo de palavras e caracteres.
pub fn contar(t: &str) -> String {
    let n = t.split_whitespace().count();
    let bruto = t.replace("\r\n", "\n");
    let com = bruto.chars().count();
    let sem = bruto.chars().filter(|c| !c.is_whitespace()).count();
    format!("{} {} · {} caracteres ({} sem espaços)", n, if n == 1 { "palavra" } else { "palavras" }, com, sem)
}

macro_rules! modo {
    ($id:expr, $k:expr, $r:expr, $d:expr, $f:expr) => {
        Modo { id: $id, tecla: $k, rotulo: $r, descricao: $d, acao: false, f: $f }
    };
}

pub static MODOS: &[Modo] = &[
    modo!("upper", 'U', "MAIÚSCULAS", "Converte todo o texto selecionado para MAIÚSCULAS. Ex.: casa nova → CASA NOVA.", |t, _| up(t)),
    modo!("lower", 'L', "minúsculas", "Converte todo o texto selecionado para minúsculas. Ex.: CASA NOVA → casa nova.", |t, _| low(t)),
    modo!("title", 'T', "Título", "Primeira letra de cada palavra em maiúscula. Artigos, preposições e conjunções do português (de, da, para, e…) ficam em minúsculas, exceto no início. Ex.: manual de uso → Manual de Uso.", titulo),
    modo!("sentence", 'S', "Sentença", "Só a primeira letra de cada frase fica em maiúscula; o resto vai para minúsculas. Ex.: ISTO É UM TESTE. OUTRA FRASE. → Isto é um teste. Outra frase.", sentenca),
    modo!("apa", 'E', "Título APA (inglês)", "Título no padrão APA: palavras pequenas do inglês (the, of, to…) e do português (de, para, no, e, o…) ficam em minúsculas, exceto no início da frase. Ex.: the art of war → The Art of War.", apa),
    modo!("invert", 'I', "iNVERTER", "Inverte a caixa de cada letra. Ex.: Casa Nova → cASA nOVA.", |t, _| inverter(t)),
    modo!("alternate", 'A', "aLtErNaDa", "Alterna minúscula e maiúscula, letra a letra. Ex.: casa nova → cAsA nOvA.", |t, _| alternar(t)),
    modo!("camel", 'C', "camelCase", "Junta as palavras sem separador; a primeira em minúscula e as demais com inicial maiúscula. Ex.: meu texto aqui → meuTextoAqui.", |t, _| {
        palavras(t).iter().enumerate().map(|(i, w)| if i > 0 { cap(w) } else { low(w) }).collect()
    }),
    modo!("pascal", 'P', "PascalCase", "Junta as palavras sem separador, todas com inicial maiúscula. Ex.: meu texto aqui → MeuTextoAqui.", |t, _| palavras(t).iter().map(|w| cap(w)).collect()),
    modo!("snake", 'N', "snake_case", "Junta as palavras em minúsculas com sublinhado. Ex.: Meu Texto Aqui → meu_texto_aqui.", |t, _| palavras(t).iter().map(|w| low(w)).collect::<Vec<_>>().join("_")),
    modo!("kebab", 'K', "kebab-case", "Junta as palavras em minúsculas com hífen. Ex.: Meu Texto Aqui → meu-texto-aqui.", |t, _| palavras(t).iter().map(|w| low(w)).collect::<Vec<_>>().join("-")),
    modo!("constant", 'O', "CONSTANT_CASE", "Junta as palavras em MAIÚSCULAS com sublinhado. Ex.: Meu Texto Aqui → MEU_TEXTO_AQUI.", |t, _| palavras(t).iter().map(|w| up(w)).collect::<Vec<_>>().join("_")),
    modo!("noaccent", 'X', "Remover acentos", "Remove acentos e cedilha. Ex.: ação, você → acao, voce.", |t, _| sem_acentos(t)),
    modo!("spaces", 'R', "Remover espaços extras", "Remove espaços no fim das linhas e reduz espaços repetidos a um só.", |t, _| espacos(t)),
    modo!("punct", 'Q', "Corrigir pontuação", "Corrige a pontuação em português: tira espaço antes de vírgula e ponto, coloca espaço depois. Não mexe em endereços de internet nem e-mails.", |t, _| pontuacao(t)),
    modo!("super", 'Y', "Sobrescrito", "Converte letras, números e sinais para sobrescrito (caracteres Unicode). Ex.: x2 → ˣ². Nem toda fonte tem todos os caracteres.", |t, _| traduz(t, &MAP_SUP)),
    modo!("sub", 'Z', "Subscrito", "Converte letras, números e sinais para subscrito (caracteres Unicode). Ex.: H2O → H₂O. Nem toda fonte tem todos os caracteres.", |t, _| traduz(t, &MAP_SUB)),
    modo!("normal", 'M', "Normalizar sobre/subscrito", "Desfaz sobrescrito e subscrito, voltando aos caracteres normais. Ex.: x² → x2.", |t, _| traduz(t, &MAP_NORMAL)),
    Modo { id: "count", tecla: 'W', rotulo: "Contar palavras", descricao: "Mostra a contagem de palavras e de caracteres do texto selecionado, sem alterá-lo.", acao: true, f: |t, _| contar(t) },
];

pub fn modo(id: &str) -> Option<&'static Modo> {
    MODOS.iter().find(|m| m.id == id)
}

const COM_PALAVRAS: &[&str] = &["title", "sentence", "apa"];

/// Converte `texto` pelo modo `modo_id`.
pub fn convert(texto: &str, modo_id: &str, o: &Opcoes) -> Result<String, String> {
    let m = modo(modo_id).ok_or_else(|| format!("Modo desconhecido: {modo_id}"))?;
    let mut r = (m.f)(texto, o);
    if COM_PALAVRAS.contains(&modo_id) {
        r = aplicar_palavras(&r, &o.palavras);
        if o.pontuacao {
            r = pontuacao(&r);
        }
    }
    Ok(r)
}
