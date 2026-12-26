//! Única parte do programa que usa a rede: uma consulta HTTPS (GET) à API de releases do GitHub.
//! Só roda quando o usuário pede "Verificar atualizações". Usa o WinHTTP do Windows, que respeita o
//! proxy e os certificados do sistema. Não envia texto, configuração nem identificador: só o IP (inerente
//! a qualquer conexão) e um User-Agent com o nome e a versão do programa.
use std::ffi::c_void;
use tweakcase::atualizacao::{CAMINHO, SERVIDOR};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Networking::WinHttp::*;

/// Limite do corpo da resposta (a de uma release tem alguns KB).
const LIMITE: usize = 512 * 1024;
/// Tempos máximos, em milissegundos: resolver nome, conectar, enviar e receber.
const TEMPOS: (i32, i32, i32, i32) = (8000, 8000, 8000, 12000);

/// Fecha o identificador do WinHTTP ao sair do escopo.
struct Alca(*mut c_void);
impl Drop for Alca {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

fn abrir(p: *mut c_void, o: &str) -> Result<Alca, String> {
    if p.is_null() {
        Err(format!("falha em {o}"))
    } else {
        Ok(Alca(p))
    }
}

/// Baixa o JSON da release mais recente. O erro é uma frase curta, própria para mostrar ao usuário.
pub fn ultima_release() -> Result<String, String> {
    unsafe {
        let agente = HSTRING::from(format!("TweakCase/{}", tweakcase::sobre::VERSAO));
        let sessao = abrir(
            WinHttpOpen(&agente, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0),
            "WinHttpOpen",
        )?;
        let _ = WinHttpSetTimeouts(sessao.0, TEMPOS.0, TEMPOS.1, TEMPOS.2, TEMPOS.3);
        let conexao = abrir(
            WinHttpConnect(sessao.0, &HSTRING::from(SERVIDOR), INTERNET_DEFAULT_HTTPS_PORT, 0),
            "WinHttpConnect",
        )?;
        let pedido = abrir(
            WinHttpOpenRequest(
                conexao.0,
                w!("GET"),
                &HSTRING::from(CAMINHO),
                PCWSTR::null(),
                PCWSTR::null(),
                std::ptr::null(),
                WINHTTP_FLAG_SECURE,
            ),
            "WinHttpOpenRequest",
        )?;
        let cabecalho: Vec<u16> = "Accept: application/vnd.github+json\r\n".encode_utf16().collect();
        let _ = WinHttpAddRequestHeaders(pedido.0, &cabecalho, WINHTTP_ADDREQ_FLAG_ADD);
        WinHttpSendRequest(pedido.0, None, None, 0, 0, 0).map_err(|_| "sem conexão com o GitHub".to_string())?;
        WinHttpReceiveResponse(pedido.0, std::ptr::null_mut()).map_err(|_| "sem resposta do GitHub".to_string())?;

        let mut codigo: u32 = 0;
        let mut tam = std::mem::size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            pedido.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut codigo as *mut u32 as *mut c_void),
            &mut tam,
            std::ptr::null_mut(),
        )
        .map_err(|_| "resposta do GitHub ilegível".to_string())?;
        if codigo != 200 {
            return Err(match codigo {
                403 | 429 => "o GitHub limitou as consultas; tente de novo mais tarde".to_string(),
                404 => "não achei nenhuma versão publicada".to_string(),
                c => format!("o GitHub respondeu com o código {c}"),
            });
        }

        let mut corpo: Vec<u8> = Vec::new();
        loop {
            let mut disponivel: u32 = 0;
            WinHttpQueryDataAvailable(pedido.0, &mut disponivel).map_err(|_| "a resposta foi interrompida".to_string())?;
            if disponivel == 0 {
                break;
            }
            let pedaco = (disponivel as usize).min(LIMITE.saturating_sub(corpo.len()));
            if pedaco == 0 {
                return Err("resposta grande demais".to_string());
            }
            let mut buf = vec![0u8; pedaco];
            let mut lidos: u32 = 0;
            WinHttpReadData(pedido.0, buf.as_mut_ptr() as *mut c_void, pedaco as u32, &mut lidos)
                .map_err(|_| "a resposta foi interrompida".to_string())?;
            if lidos == 0 {
                break;
            }
            corpo.extend_from_slice(&buf[..lidos as usize]);
        }
        String::from_utf8(corpo).map_err(|_| "resposta inesperada do GitHub".to_string())
    }
}
