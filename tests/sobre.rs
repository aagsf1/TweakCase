use altercase::sobre::{url_permitida, AUTOR, DATA, SITE, VERSAO};

#[test]
fn aceita_so_enderecos_do_projeto() {
    assert!(url_permitida(SITE));
    assert!(url_permitida(&format!("{SITE}/releases")));
    assert!(url_permitida(&format!("{SITE}/blob/main/PRIVACY.md")));
    assert!(url_permitida(&format!("{SITE}?tab=readme")));
    assert!(!url_permitida("https://github.com/aagsf1/altercase-falso"));
    assert!(!url_permitida("https://github.com/aagsf1/outro"));
    assert!(!url_permitida("https://exemplo.com/https://github.com/aagsf1/altercase"));
    assert!(!url_permitida("file:///C:/Windows/System32/calc.exe"));
    assert!(!url_permitida(&format!("{SITE}/x y")));
    assert!(!url_permitida(""));
}

#[test]
fn versao_e_data_vem_da_compilacao() {
    assert_eq!(VERSAO, env!("CARGO_PKG_VERSION"));
    assert_eq!(DATA.len(), 10, "data no formato AAAA-MM-DD: {DATA}");
    assert_ne!(DATA, "desconhecida");
}

#[test]
fn autor_igual_ao_do_arquivo_license() {
    let licenca = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/LICENSE")).unwrap();
    assert!(licenca.contains(&format!("Copyright (c) 2026 {AUTOR}")));
}
