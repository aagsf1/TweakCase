use altercase::convert::{contar, convert, Opcoes, MODOS};

fn c(t: &str, m: &str) -> String {
    convert(t, m, &Opcoes::default()).unwrap()
}
fn co(t: &str, m: &str, o: &Opcoes) -> String {
    convert(t, m, o).unwrap()
}
fn sem_siglas() -> Opcoes {
    Opcoes { siglas: false, ..Default::default() }
}
fn palavras(p: &[&str]) -> Opcoes {
    Opcoes { palavras: p.iter().map(|s| s.to_string()).collect(), ..Default::default() }
}

#[test]
fn maiusculas_e_minusculas_com_acentos() {
    assert_eq!(c("ação é São João", "upper"), "AÇÃO É SÃO JOÃO");
    assert_eq!(c("AÇÃO É SÃO JOÃO", "lower"), "ação é são joão");
}

#[test]
fn eszett_vira_ss_em_maiusculas() {
    assert_eq!(c("straße", "upper"), "STRASSE");
}

#[test]
fn titulo_respeita_palavras_pequenas_do_portugues() {
    assert_eq!(co("o TRIBUNAL da região do maranhão", "title", &sem_siglas()), "O Tribunal da Região do Maranhão");
    assert_eq!(c("a casa de papel", "title"), "A Casa de Papel");
}

#[test]
fn sentenca_capitaliza_apos_ponto_interrogacao_e_quebra_de_linha() {
    assert_eq!(c("OLÁ. COMO VAI? BEM!\nOUTRA LINHA", "sentence"), "Olá. Como vai? Bem!\nOutra linha");
}

#[test]
fn inverter_e_alternar() {
    assert_eq!(c("Olá Mundo", "invert"), "oLÁ mUNDO");
    assert_eq!(c("abc def", "alternate"), "aBc DeF");
}

#[test]
fn estilos_de_programacao() {
    assert_eq!(c("minha variável nova", "camel"), "minhaVariávelNova");
    assert_eq!(c("minha variável nova", "pascal"), "MinhaVariávelNova");
    assert_eq!(c("minhaVariavelNova", "snake"), "minha_variavel_nova");
    assert_eq!(c("Minha Variavel Nova", "kebab"), "minha-variavel-nova");
    assert_eq!(c("minhaVariavelNova", "constant"), "MINHA_VARIAVEL_NOVA");
    assert_eq!(c("XMLParser", "snake"), "xml_parser");
}

#[test]
fn remover_acentos_mantem_o_resto() {
    assert_eq!(c("Ação, São João — ñ", "noaccent"), "Acao, Sao Joao — n");
}

#[test]
fn texto_vazio_e_modo_invalido() {
    for m in MODOS.iter().filter(|m| !m.acao) {
        assert_eq!(c("", m.id), "");
    }
    assert!(convert("x", "nao-existe", &Opcoes::default()).is_err());
}

#[test]
fn teclas_dos_modos_sao_unicas() {
    let mut t: Vec<char> = MODOS.iter().map(|m| m.tecla).collect();
    t.sort();
    t.dedup();
    assert_eq!(t.len(), MODOS.len());
}

#[test]
fn siglas_sao_mantidas_em_titulo_e_sentenca_quando_ha_minusculas() {
    assert_eq!(c("o trt e o CNJ publicaram", "title"), "O Trt e o CNJ Publicaram");
    assert_eq!(c("o TRT publicou. o CNJ também", "sentence"), "O TRT publicou. O CNJ também");
    // texto todo em maiúsculas é convertido por inteiro
    assert_eq!(c("O TRIBUNAL DA REGIÃO", "title"), "O Tribunal da Região");
    assert_eq!(c("o TRT publicou", "upper"), "O TRT PUBLICOU");
}

#[test]
fn palavras_proprias_valem_em_titulo_e_sentenca_e_respeitam_fronteiras() {
    let o = palavras(&["FedEx", "TRT-16", "PJe"]);
    assert_eq!(co("envio pela fedex no trt-16", "title", &o), "Envio pela FedEx no TRT-16");
    assert_eq!(co("o pje é usado. fedexa não muda", "sentence", &o), "O PJe é usado. Fedexa não muda");
    assert_eq!(co("FEDEX", "lower", &o), "fedex");
}

#[test]
fn titulo_mantem_minusculas_palavras_pequenas_do_portugues() {
    assert_eq!(c("manual de uso para o programa no trabalho", "title"), "Manual de Uso para o Programa no Trabalho");
    assert_eq!(c("a casa e o jardim", "title"), "A Casa e o Jardim");
    assert_eq!(c("DE PARA NO", "title"), "De para no");
    assert_eq!(c("introdução: o início. a seguir, de novo", "title"), "Introdução: O Início. A Seguir, de Novo");
}

#[test]
fn titulo_com_palavras_pequenas_do_ingles() {
    assert_eq!(c("the art of war and peace: a study in contrasts", "title"), "The Art of War and Peace: A Study in Contrasts");
    assert_eq!(c("how to be self-aware with others", "title"), "How to Be Self-Aware With Others");
    assert_eq!(c("what is it for", "title"), "What Is It For");
}

#[test]
fn espacos_extras() {
    assert_eq!(c("um   dois \t tres   \n  recuo  mantido ", "spaces"), "um dois tres\n  recuo mantido");
    // quebra de linha do Windows
    assert_eq!(c("a  b  \r\n  c ", "spaces"), "a b\r\n  c");
}

#[test]
fn pontuacao_em_portugues() {
    assert_eq!(c("Olá ,mundo ;tudo  bem ?", "punct"), "Olá, mundo; tudo bem?");
    assert_eq!(c("Veio ontem?.", "punct"), "Veio ontem?");
    assert_eq!(c("( texto )", "punct"), "(texto)");
    assert_eq!(c("Custa 1,5 e 10:30 em std::vector", "punct"), "Custa 1,5 e 10:30 em std::vector");
    assert_eq!(c("veja https://x.com/a?q=1,2 e a,b", "punct"), "veja https://x.com/a?q=1,2 e a, b");
    assert_eq!(c("Espere...", "punct"), "Espere...");
}

#[test]
fn pontuacao_automatica_opcional_em_titulo() {
    let o = Opcoes { pontuacao: true, ..Default::default() };
    assert_eq!(co("olá ,mundo", "sentence", &o), "Olá, mundo");
    assert_eq!(c("olá ,mundo", "sentence"), "Olá ,mundo");
}

#[test]
fn sobrescrito_subscrito_e_normalizar() {
    assert_eq!(c("x2 + y10", "super"), "ˣ² ⁺ ʸ¹⁰");
    assert_eq!(c("H2O", "sub"), "H₂O");
    assert_eq!(c("m² H₂O", "normal"), "m2 H2O");
    assert_eq!(c(&c("a(1)=b", "super"), "normal"), "a(1)=b");
}

#[test]
fn contar_palavras() {
    assert_eq!(c("um dois  três", "count"), "3 palavras · 13 caracteres (10 sem espaços)");
    assert_eq!(c("oi", "count"), "1 palavra · 2 caracteres (2 sem espaços)");
    assert_eq!(c("", "count"), "0 palavras · 0 caracteres (0 sem espaços)");
    assert_eq!(contar("a\r\nb"), "2 palavras · 3 caracteres (2 sem espaços)");
}

#[test]
fn tabelas_de_sobrescrito_tem_o_mesmo_tamanho() {
    // Uma tabela desalinhada trocaria letras silenciosamente.
    let tudo = "0123456789+-=()abcdefghijklmnoprstuvwxyzABDEGHIJKLMNOPRTUVW";
    let sup = c(tudo, "super");
    assert_eq!(sup.chars().count(), tudo.chars().count());
    assert_eq!(c(&sup, "normal"), tudo);
    let sub_de = "0123456789+-=()aehijklmnoprstuvx";
    assert_eq!(c(&c(sub_de, "sub"), "normal"), sub_de);
}
