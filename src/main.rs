#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod app;

#[cfg(windows)]
fn main() {
    app::executar();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("O TweakCase é um aplicativo para Windows. A lógica de conversão pode ser testada com `cargo test`.");
}
