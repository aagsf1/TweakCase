use tweakcase::convert::Opcoes;
use tweakcase::html::{cf_html_extrair, cf_html_montar, converter_cf_html, converter_html};

fn h(html: &str, modo: &str) -> Option<String> {
    converter_html(html, modo, &Opcoes::default())
}

#[test]
fn preserva_tags_e_converte_so_o_texto() {
    assert_eq!(
        h(r#"<b>olá</b> <a href="https://X.com/Abc">mundo</a>"#, "upper").unwrap(),
        r#"<b>OLÁ</b> <a href="https://X.com/Abc">MUNDO</a>"#
    );
}

#[test]
fn sentenca_atravessa_marcacoes_inline_e_reinicia_em_blocos() {
    assert_eq!(
        h("<p>OLÁ <b>MUNDO</b>. TUDO</p><p>BEM</p>", "sentence").unwrap(),
        "<p>Olá <b>mundo</b>. Tudo</p><p>Bem</p>"
    );
}

#[test]
fn entidades_sao_preservadas() {
    assert_eq!(h("<p>a &amp; b&nbsp;c &lt;d&gt; &eacute;</p>", "upper"), None); // desconhecida: recusa
    assert_eq!(h("<p>a &amp; b&nbsp;c &lt;d&gt;</p>", "upper").unwrap(), "<p>A &amp; B&nbsp;C &lt;D&gt;</p>");
    assert_eq!(h("<p>&#231;&#x61;</p>", "upper").unwrap(), "<p>ÇA</p>");
}

#[test]
fn script_style_head_e_comentarios_nao_sao_tocados() {
    let html = "<!--StartFragment--><style>p { color: red }</style><span style=\"color:red\">teste</span><!--EndFragment-->";
    assert_eq!(
        h(html, "upper").unwrap(),
        "<!--StartFragment--><style>p { color: red }</style><span style=\"color:red\">TESTE</span><!--EndFragment-->"
    );
    let doc = "<html><head><title>meu título</title></head><body>corpo</body></html>";
    assert_eq!(h(doc, "upper").unwrap(), "<html><head><title>meu título</title></head><body>CORPO</body></html>");
}

#[test]
fn recusa_quando_o_comprimento_muda_ou_o_modo_nao_e_seguro() {
    assert_eq!(h("<b>straße</b>", "upper"), None); // ß -> SS
    assert_eq!(h("<b>olá mundo</b>", "snake"), None);
    assert_eq!(h("<b>a  b</b>", "spaces"), None);
    assert_eq!(h("<img src=\"x.png\">", "upper"), None);
}

#[test]
fn titulo_com_siglas_e_palavras_proprias_em_html() {
    let o = Opcoes { palavras: vec!["TRT-16".into()], ..Default::default() };
    assert_eq!(
        converter_html("<p>o <i>trt-16</i> usa o CNJ</p>", "title", &o).unwrap(),
        "<p>O <i>TRT-16</i> Usa o CNJ</p>"
    );
}

#[test]
fn cf_html_ida_e_volta() {
    let doc = "<html><body><!--StartFragment--><b>olá</b> ação<!--EndFragment--></body></html>";
    let bytes = cf_html_montar(doc);
    let cab = String::from_utf8_lossy(&bytes[..120]).into_owned();
    assert!(cab.starts_with("Version:0.9\r\nStartHTML:"));
    // Os deslocamentos do cabeçalho apontam para os lugares certos (em bytes).
    let num = |k: &str| -> usize {
        let i = cab.find(k).unwrap() + k.len();
        cab[i..i + 10].parse().unwrap()
    };
    let todo = String::from_utf8(bytes.clone()).unwrap();
    assert_eq!(&todo[num("StartFragment:")..num("EndFragment:")], "<b>olá</b> ação");
    assert_eq!(&todo[num("StartHTML:")..num("EndHTML:")], doc);
    assert_eq!(cf_html_extrair(&bytes).unwrap(), doc);
}

#[test]
fn cf_html_sem_marcadores_vira_fragmento() {
    let bytes = cf_html_montar("<b>x</b>");
    let doc = cf_html_extrair(&bytes).unwrap();
    assert!(doc.contains("<!--StartFragment--><b>x</b><!--EndFragment-->"));
}

#[test]
fn cf_html_converte_so_o_fragmento_e_mantem_estilos_do_cabecalho() {
    let doc = "<html><head><style>.a{color:red}</style></head><body>fora<!--StartFragment--><b>dentro</b><!--EndFragment--></body></html>";
    let r = converter_cf_html(doc, "upper", &Opcoes::default()).unwrap();
    assert_eq!(r, "<html><head><style>.a{color:red}</style></head><body>fora<!--StartFragment--><b>DENTRO</b><!--EndFragment--></body></html>");
}

#[test]
fn cf_html_extrair_aceita_texto_com_nul_final() {
    let mut b = cf_html_montar("<i>a</i>");
    b.push(0);
    assert!(cf_html_extrair(&b).unwrap().contains("<i>a</i>"));
}

#[test]
fn html_do_google_docs_perde_o_identificador_interno_ao_converter() {
    // Parecido com o que o Chrome coloca na área de transferência ao copiar do Google Docs.
    let docs = "<meta charset='utf-8'><b style=\"font-weight:normal;\" id=\"docs-internal-guid-1a2b3c4d-7fff-1234-abcd-0123456789ab\"><span style=\"font-size:11pt;font-family:Arial,sans-serif;white-space:pre-wrap;\">meu texto de teste</span></b>";
    let r = converter_html(docs, "upper", &Opcoes::default()).expect("deve converter");
    assert!(r.contains("MEU TEXTO DE TESTE"), "{r}");
    assert!(!r.contains("docs-internal-guid"), "{r}");
    assert!(r.contains("font-weight:normal"), "o resto da marcação deve ficar: {r}");
}

#[test]
fn identificador_do_docs_com_aspas_simples_tambem_sai() {
    let r = tweakcase::html::sem_guid_docs("<b id='docs-internal-guid-xyz' class=\"a\">oi</b>");
    assert_eq!(r, "<b class=\"a\">oi</b>");
}

#[test]
fn corrigir_acentuacao_funciona_em_html_e_entre_tags() {
    let r = converter_html("<p>voce <b>nao</b> tem vo<i>ce</i></p>", "accents", &Opcoes::default()).expect("deve converter");
    assert_eq!(r, "<p>você <b>não</b> tem vo<i>cê</i></p>");
}
