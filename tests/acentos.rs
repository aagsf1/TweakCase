use tweakcase::acentos::{corrigir, total_palavras};
use tweakcase::convert::{convert, Opcoes};

#[test]
fn lista_embutida_carrega() {
    assert!(total_palavras() > 15000, "{}", total_palavras());
}

#[test]
fn corrige_palavras_comuns() {
    assert_eq!(corrigir("voce nao tem informacao"), "você não tem informação");
    assert_eq!(corrigir("A decisao do orgao e juridica."), "A decisão do órgão e jurídica.");
    assert_eq!(corrigir("ate ja so ha la tambem"), "até já só há lá também");
    assert_eq!(corrigir("historia, musica e numero"), "história, música e número");
}

#[test]
fn preserva_a_caixa() {
    assert_eq!(corrigir("Voce"), "Você");
    assert_eq!(corrigir("VOCE NAO"), "VOCÊ NÃO");
    assert_eq!(corrigir("Sao Paulo"), "São Paulo");
    assert_eq!(corrigir("SAO PAULO"), "SÃO PAULO");
}

#[test]
fn nao_mexe_em_casos_ambiguos() {
    // dependem do contexto: continuam como estão
    assert_eq!(corrigir("esta casa e para voce"), "esta casa e para você");
    assert_eq!(corrigir("ele pode, eles podem; ele tem"), "ele pode, eles podem; ele tem");
    // verbos comuns que são palavra por si
    assert_eq!(corrigir("eu duvida inicio faca"), "eu duvida inicio faca");
}

#[test]
fn nao_mexe_no_que_ja_esta_certo() {
    let t = "Você não tem informação. Já até é só.";
    assert_eq!(corrigir(t), t);
}

#[test]
fn preserva_espacos_pontuacao_e_quebras() {
    assert_eq!(corrigir("  voce,\r\n\tnao!  (tambem)"), "  você,\r\n\tnão!  (também)");
}

#[test]
fn protege_enderecos_codigo_e_siglas() {
    assert_eq!(corrigir("https://site.com/voce voce@dominio.com"), "https://site.com/voce voce@dominio.com");
    assert_eq!(corrigir("C:\\pasta\\nao.txt"), "C:\\pasta\\nao.txt");
    assert_eq!(corrigir("meu_nao_valor x2 v1a"), "meu_nao_valor x2 v1a");
    assert_eq!(corrigir("iPhone SA"), "iPhone SA");
}

#[test]
fn funciona_pelo_modo() {
    let r = convert("voce nao sabe", "accents", &Opcoes::default()).unwrap();
    assert_eq!(r, "você não sabe");
}

#[test]
fn nao_muda_o_numero_de_caracteres() {
    // o tratamento de HTML exige o mesmo comprimento
    for t in ["informacao", "SAO PAULO", "coracao e maos"] {
        assert_eq!(corrigir(t).chars().count(), t.chars().count(), "{t}");
    }
}

#[test]
fn texto_corrido_de_exemplo() {
    let entrada = "Considerando a necessidade de regulamentacao do processo administrativo, o orgao julgador decidiu que a conclusao do relatorio sera publicada no diario oficial, conforme a legislacao vigente. Nao ha duvida sobre a competencia da secretaria.";
    let esperado = "Considerando a necessidade de regulamentação do processo administrativo, o órgão julgador decidiu que a conclusão do relatório será publicada no diário oficial, conforme a legislação vigente. Não há duvida sobre a competência da secretaria.";
    assert_eq!(corrigir(entrada), esperado);
}

#[test]
fn corrige_acento_no_lugar_errado_ou_incompleto() {
    assert_eq!(corrigir("basíca"), "básica");
    assert_eq!(corrigir("Basíca informaçao"), "Básica informação");
    assert_eq!(corrigir("VOCÉ"), "VOCÊ");
    assert_eq!(corrigir("nâo"), "não");
}

#[test]
fn palavras_ja_corretas_e_ambiguas_continuam_iguais() {
    let t = "básica está pôde têm país canção estação história você não";
    assert_eq!(corrigir(t), t);
}
