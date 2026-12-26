use tweakcase::atualizacao::{analisar_com, eh_mais_nova, versao_numerica, Resultado};
use tweakcase::sobre::url_permitida;

#[test]
fn le_versoes_validas_e_rejeita_o_resto() {
    assert_eq!(versao_numerica("0.6.2"), Some((0, 6, 2)));
    assert_eq!(versao_numerica("v1.10.0"), Some((1, 10, 0)));
    for ruim in ["", "v", "1", "1.2", "1.2.3.4", "1.2.x", "1..3", "1.2.3-beta", "a.b.c", "1.2.-3", "1.2.3 ", "1.2.9999999"] {
        assert_eq!(versao_numerica(ruim), None, "{ruim:?}");
    }
}

#[test]
fn compara_numericamente_e_nao_como_texto() {
    assert!(eh_mais_nova("0.6.10", "0.6.9"));
    assert!(eh_mais_nova("0.10.0", "0.9.9"));
    assert!(eh_mais_nova("1.0.0", "0.99.99"));
    assert!(!eh_mais_nova("0.6.2", "0.6.2"));
    assert!(!eh_mais_nova("0.6.1", "0.6.2"));
    assert!(!eh_mais_nova("lixo", "0.6.2"));
    assert!(!eh_mais_nova("0.7.0", "lixo"));
}

#[test]
fn detecta_versao_nova_e_monta_o_endereco_localmente() {
    let json = r#"{"tag_name":"v0.7.0","html_url":"https://malicioso.example/x","draft":false,"prerelease":false}"#;
    match analisar_com(json, "0.6.2").unwrap() {
        Resultado::Nova { versao, atual, url } => {
            assert_eq!(versao, "0.7.0");
            assert_eq!(atual, "0.6.2");
            assert_eq!(url, "https://github.com/aagsf1/tweakcase/releases/tag/v0.7.0");
            assert!(url_permitida(&url));
        }
        outro => panic!("{outro:?}"),
    }
}

#[test]
fn versao_igual_ou_mais_antiga_conta_como_atualizado() {
    for tag in ["v0.6.2", "v0.6.1", "0.5.0"] {
        let json = format!(r#"{{"tag_name":"{tag}"}}"#);
        assert_eq!(analisar_com(&json, "0.6.2").unwrap(), Resultado::Atualizado { atual: "0.6.2".into() }, "{tag}");
    }
}

#[test]
fn rascunho_e_prelancamento_sao_ignorados() {
    for extra in [r#""draft":true"#, r#""prerelease":true"#] {
        let json = format!(r#"{{"tag_name":"v9.9.9",{extra}}}"#);
        assert!(matches!(analisar_com(&json, "0.6.2").unwrap(), Resultado::Atualizado { .. }), "{extra}");
    }
}

#[test]
fn respostas_estranhas_viram_erro_e_nunca_endereco() {
    for ruim in ["", "não é json", "[]", "{}", r#"{"tag_name":null}"#, r#"{"tag_name":"v1.2.3/../../x"}"#, r#"{"tag_name":"v1.2"}"#] {
        assert!(analisar_com(ruim, "0.6.2").is_err(), "{ruim:?}");
    }
}
