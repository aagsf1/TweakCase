// Embute ícone, versão e manifesto no .exe (só quando o destino é Windows).
/// Data da versão atual, lida da primeira linha "## X.Y.Z (AAAA-MM-DD)" correspondente do CHANGELOG.md.
fn data_da_versao() -> String {
    let versao = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let prefixo = format!("## {versao} (");
    if let Ok(texto) = std::fs::read_to_string("CHANGELOG.md") {
        for linha in texto.lines() {
            if let Some(resto) = linha.strip_prefix(&prefixo) {
                if let Some(data) = resto.split(')').next() {
                    return data.trim().to_string();
                }
            }
        }
    }
    println!("cargo:warning=CHANGELOG.md não tem a entrada da versão {versao}");
    "desconhecida".to_string()
}

fn main() {
    println!("cargo:rerun-if-changed=CHANGELOG.md");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rustc-env=ALTERCASE_DATA={}", data_da_versao());
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/altercase.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico")
            .set_manifest_file("assets/altercase.manifest")
            .set("ProductName", "AlterCase")
            .set("FileDescription", "AlterCase - conversor de maiúsculas e minúsculas")
            .set("InternalName", "altercase")
            .set("OriginalFilename", "altercase.exe")
            .set("CompanyName", "Ary S. Filho")
            .set("LegalCopyright", "Copyright (c) 2026 Ary S. Filho. Licença MIT.");
        if let Err(e) = res.compile() {
            panic!("falha ao embutir recursos do Windows: {e}");
        }
    }
}
