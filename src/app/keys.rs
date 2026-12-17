//! Envio de Ctrl+C e Ctrl+V ao programa em foco, direto pela API do Windows (SendInput).
use std::mem::size_of;
use std::time::{Duration, Instant};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
    VIRTUAL_KEY, VK_C, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT, VK_V,
};

fn modificadores_soltos() -> bool {
    [VK_SHIFT, VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]
        .iter()
        .all(|vk| unsafe { (GetAsyncKeyState(vk.0 as i32) as u16) & 0x8000 == 0 })
}

/// Espera você soltar Shift/Ctrl/Alt/Windows (as teclas do atalho) para não misturá-las com Ctrl+C/V.
fn esperar_soltar() {
    let limite = Instant::now() + Duration::from_millis(1200);
    while !modificadores_soltos() && Instant::now() < limite {
        std::thread::sleep(Duration::from_millis(15));
    }
}

fn tecla(vk: VIRTUAL_KEY, soltar: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if soltar { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn ctrl_mais(letra: VIRTUAL_KEY) -> Result<(), String> {
    esperar_soltar();
    let entradas = [tecla(VK_CONTROL, false), tecla(letra, false), tecla(letra, true), tecla(VK_CONTROL, true)];
    let n = unsafe { SendInput(&entradas, size_of::<INPUT>() as i32) };
    if n as usize == entradas.len() {
        Ok(())
    } else {
        Err("o Windows bloqueou o envio de teclas (programa em modo administrador?)".into())
    }
}

pub fn copiar() -> Result<(), String> {
    ctrl_mais(VK_C)
}

pub fn colar() -> Result<(), String> {
    ctrl_mais(VK_V)
}
