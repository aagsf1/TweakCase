//! Aviso discreto perto do cursor: janela Win32 nativa que NÃO ativa (não rouba o foco,
//! senão o Ctrl+V iria para o lugar errado) e ignora o mouse.
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreateRoundRectRgn, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
    GetDC, GetMonitorInfoW, GetTextExtentPoint32W, InvalidateRect, MonitorFromPoint, ReleaseDC, SelectObject, SetBkMode, SetTextColor, SetWindowRgn,
    CLEARTYPE_QUALITY, DEFAULT_CHARSET, DT_CENTER, DT_SINGLELINE, DT_VCENTER, FW_NORMAL, HFONT, PAINTSTRUCT,
    MONITORINFO, MONITOR_DEFAULTTONEAREST, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetCursorPos, PeekMessageW, RegisterClassW, SetLayeredWindowAttributes,
    SetWindowPos, ShowWindow, TranslateMessage, HWND_TOPMOST, LWA_ALPHA, MSG, PM_REMOVE, SWP_NOACTIVATE, SW_HIDE,
    SW_SHOWNOACTIVATE, WM_ERASEBKGND, WM_PAINT, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

static TEXTO: Mutex<String> = Mutex::new(String::new());

#[derive(Clone)]
pub struct Toast {
    tx: Sender<(String, u64)>,
}

impl Toast {
    pub fn mostrar(&self, texto: &str, ms: u64) {
        let _ = self.tx.send((texto.to_string(), ms));
    }
}

pub fn iniciar() -> Toast {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        // Se a janela não puder ser criada, o app segue funcionando sem avisos.
        unsafe { laco(rx) };
    });
    Toast { tx }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

unsafe extern "system" fn proc_janela(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut r);
            let pincel = CreateSolidBrush(COLORREF(0x0037_291F)); // BGR de #1f2937
            FillRect(hdc, &r, pincel);
            let _ = DeleteObject(pincel.into());
            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, COLORREF(0x00FB_F9F9));
            let fonte = fonte();
            let antiga = SelectObject(hdc, fonte.into());
            let mut t = wide(&TEXTO.lock().map(|g| g.clone()).unwrap_or_default());
            DrawTextW(hdc, &mut t, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            SelectObject(hdc, antiga);
            let _ = DeleteObject(fonte.into());
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe fn fonte() -> HFONT {
    CreateFontW(-20, 0, 0, 0, FW_NORMAL.0 as i32, 0, 0, 0, DEFAULT_CHARSET, Default::default(), Default::default(),
        CLEARTYPE_QUALITY, 0, w!("Segoe UI"))
}

unsafe fn medir(hwnd: HWND, texto: &str) -> (i32, i32) {
    let hdc = GetDC(Some(hwnd));
    let f = fonte();
    let antiga = SelectObject(hdc, f.into());
    let t = wide(texto);
    let mut tam = SIZE::default();
    let _ = GetTextExtentPoint32W(hdc, &t, &mut tam);
    SelectObject(hdc, antiga);
    let _ = DeleteObject(f.into());
    ReleaseDC(Some(hwnd), hdc);
    (tam.cx + 36, tam.cy + 20)
}

/// Posição do aviso: abaixo e à direita do cursor, mas sempre dentro da área útil do monitor
/// (perto da bandeja, na borda direita/inferior, vai para a esquerda/acima do cursor).
unsafe fn posicionar(p: windows::Win32::Foundation::POINT, w: i32, h: i32) -> (i32, i32) {
    let mut x = p.x + 16;
    let mut y = p.y + 20;
    let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    if GetMonitorInfoW(MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST), &mut mi).as_bool() {
        let a = mi.rcWork;
        if x + w > a.right {
            x = p.x - 16 - w;
        }
        if y + h > a.bottom {
            y = p.y - 20 - h;
        }
        x = x.min(a.right - w).max(a.left);
        y = y.min(a.bottom - h).max(a.top);
    }
    (x, y)
}

unsafe fn laco(rx: Receiver<(String, u64)>) {
    let Ok(hinst) = GetModuleHandleW(None) else { return };
    let classe = w!("TweakCaseAviso");
    let wc = WNDCLASSW {
        lpfnWndProc: Some(proc_janela),
        hInstance: hinst.into(),
        lpszClassName: classe,
        ..Default::default()
    };
    if RegisterClassW(&wc) == 0 {
        return;
    }
    let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT;
    let Ok(hwnd) = CreateWindowExW(ex, classe, PCWSTR::null(), WS_POPUP, 0, 0, 10, 10, None, None, Some(hinst.into()), None)
    else {
        return;
    };
    let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 235, LWA_ALPHA);

    while let Ok((mut texto, mut ms)) = rx.recv() {
        loop {
            if let Ok(mut g) = TEXTO.lock() {
                *g = texto.clone();
            }
            let (w, h) = medir(hwnd, &texto);
            let mut p = windows::Win32::Foundation::POINT::default();
            let _ = GetCursorPos(&mut p);
            let (x, y) = posicionar(p, w, h);
            let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), x, y, w, h, SWP_NOACTIVATE);
            let rgn = CreateRoundRectRgn(0, 0, w + 1, h + 1, 14, 14);
            SetWindowRgn(hwnd, Some(rgn), true);
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            let _ = InvalidateRect(Some(hwnd), None, true);

            // Mantém a janela viva processando mensagens; um aviso novo substitui o atual.
            let fim = Instant::now() + Duration::from_millis(ms);
            let mut novo = None;
            while Instant::now() < fim {
                let mut m = MSG::default();
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
                if let Ok(n) = rx.try_recv() {
                    novo = Some(n);
                    break;
                }
                std::thread::sleep(Duration::from_millis(15));
            }
            match novo {
                Some((t, m)) => {
                    texto = t;
                    ms = m;
                }
                None => break,
            }
        }
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
}
