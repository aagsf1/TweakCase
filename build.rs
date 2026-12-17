// Embute ícone, versão e manifesto no .exe (só quando o destino é Windows).
fn main() {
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
            .set("LegalCopyright", "MIT License");
        if let Err(e) = res.compile() {
            panic!("falha ao embutir recursos do Windows: {e}");
        }
    }
}
