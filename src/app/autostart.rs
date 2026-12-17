//! "Iniciar com o sistema": valor em HKEY_CURRENT_USER\...\Run (não exige administrador).
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
use winreg::RegKey;

const CHAVE: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NOME: &str = "AlterCase";

pub fn ativo() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(CHAVE, KEY_READ)
        .and_then(|k| k.get_value::<String, _>(NOME))
        .is_ok()
}

pub fn definir(ligado: bool) {
    let Ok(k) = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(CHAVE, KEY_WRITE) else { return };
    if ligado {
        if let Ok(exe) = std::env::current_exe() {
            let _ = k.set_value(NOME, &format!("\"{}\"", exe.display()));
        }
    } else {
        let _ = k.delete_value(NOME);
    }
}
