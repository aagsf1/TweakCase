use tweakcase::config::{analisar_atalho, normalizar, validar, Config};
use serde_json::json;

#[test]
fn padrao_e_valido() {
    assert!(validar(&Config::default()).is_empty());
    assert_eq!(normalizar(&json!(null)), Config::default());
    assert_eq!(normalizar(&json!([1, 2])), Config::default());
    assert_eq!(normalizar(&json!({})), Config::default());
}

#[test]
fn normalizar_ignora_lixo_e_mantem_o_que_presta() {
    let c = normalizar(&json!({
        "paleta": " Alt+F2 ",
        "diretos": { "upper": null, "camel": "Ctrl+Alt+C", "inexistente": "Ctrl+Alt+Z", "lower": 42 },
        "indicador": "sim", "metodoAlternativo": true, "palavras": ["FedEx", " fedex ", "", "TRT-16", 7]
    }));
    let pad = Config::default();
    assert_eq!(c.paleta, "Alt+F2");
    assert_eq!(c.diretos["upper"], None);
    assert_eq!(c.diretos["camel"].as_deref(), Some("Ctrl+Alt+C"));
    assert_eq!(c.diretos["lower"], pad.diretos["lower"]);
    assert!(!c.diretos.contains_key("inexistente"));
    assert!(c.indicador); // não-booleano é ignorado
    assert!(c.metodo_alternativo);
    assert_eq!(c.palavras, vec!["FedEx", "TRT-16", "7"]);
}

#[test]
fn atalhos_validos() {
    for a in ["Ctrl+Alt+U", "CommandOrControl+Shift+Space", "Alt+F12", "Super+Alt+1", "Ctrl+Alt+Up"] {
        assert!(analisar_atalho(a).is_ok(), "{a}");
    }
}

#[test]
fn atalhos_invalidos() {
    for a in ["", "U", "Shift+U", "Ctrl+", "Ctrl+Alt+Foo", "Hyper+U", "Ctrl+Alt+F25"] {
        assert!(analisar_atalho(a).is_err(), "{a}");
    }
}

#[test]
fn duplicatas_sao_detectadas_mesmo_com_apelidos_e_ordem_diferentes() {
    let c = normalizar(&json!({ "paleta": "Alt+Ctrl+U", "diretos": { "upper": "CommandOrControl+Alt+U" } }));
    let e = validar(&c);
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].campo, "upper");
    assert!(e[0].erro.contains("mesmo atalho"));
}

#[test]
fn atalho_invalido_e_reportado_com_o_campo() {
    let c = normalizar(&json!({ "diretos": { "kebab": "K" } }));
    let campos: Vec<_> = validar(&c).into_iter().map(|p| p.campo).collect();
    assert_eq!(campos, vec!["kebab"]);
}

#[test]
fn serializa_com_os_nomes_do_config_json() {
    let v = serde_json::to_value(Config::default()).unwrap();
    for k in ["paleta", "diretos", "indicador", "metodoAlternativo", "manterSiglas", "palavras", "pontuacaoAutomatica"] {
        assert!(v.get(k).is_some(), "{k}");
    }
}

#[test]
fn config_antiga_com_o_modo_apa_removido_continua_valida() {
    let cfg = normalizar(&json!({ "diretos": { "apa": "CommandOrControl+Alt+E", "title": "CommandOrControl+Alt+T" } }));
    assert!(!cfg.diretos.contains_key("apa"));
    assert_eq!(cfg.diretos.get("title").cloned().flatten().as_deref(), Some("CommandOrControl+Alt+T"));
    assert!(validar(&cfg).is_empty());
}
