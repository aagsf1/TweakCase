//! Informações da seção "Sobre" e a lista de endereços que o programa aceita abrir no navegador.

/// Versão do programa (a do `Cargo.toml`).
pub const VERSAO: &str = env!("CARGO_PKG_VERSION");
/// Data da versão, lida do `CHANGELOG.md` na compilação (AAAA-MM-DD).
pub const DATA: &str = env!("ALTERCASE_DATA");
/// Autor e titular dos direitos (o mesmo do arquivo LICENSE).
pub const AUTOR: &str = "Ary S. Filho";
/// Página do projeto.
pub const SITE: &str = "https://github.com/aagsf1/altercase";

/// Só endereços do repositório do projeto podem ser abertos a partir da janela de configurações.
pub fn url_permitida(url: &str) -> bool {
    match url.strip_prefix(SITE) {
        Some("") => true,
        Some(resto) => resto.starts_with(['/', '?', '#']) && !url.chars().any(|c| c.is_control() || c == ' '),
        None => false,
    }
}
