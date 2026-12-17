'use strict';
// Envia Ctrl/Cmd+C e Ctrl/Cmd+V ao aplicativo em foco.
// No Windows usa um PowerShell residente (evita ~0,3 s de partida a cada tecla) que também
// espera você soltar Ctrl/Alt/Shift/Win antes de enviar a tecla. Se o ajudante falhar,
// volta ao PowerShell avulso.
const { spawn, execFile } = require('child_process');

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const PS = `
$ErrorActionPreference = 'Stop'
Add-Type -Namespace W -Name K -MemberDefinition '[DllImport("user32.dll")] public static extern short GetAsyncKeyState(int v);'
$sh = New-Object -ComObject WScript.Shell
[Console]::Out.WriteLine('ready')
while ($true) {
  $l = [Console]::In.ReadLine()
  if ($l -eq $null) { break }
  $t = 0
  while ($t -lt 60) {
    $down = $false
    foreach ($k in 0x10,0x11,0x12,0x5B,0x5C) {
      if (([W.K]::GetAsyncKeyState($k) -band 0x8000) -ne 0) { $down = $true }
    }
    if (-not $down) { break }
    Start-Sleep -Milliseconds 20
    $t++
  }
  $sh.SendKeys($l)
  [Console]::Out.WriteLine('ok')
}
`;

function execTecla(acao) {
  return new Promise((resolve, reject) => {
    const cb = (err) => (err ? reject(err) : resolve());
    if (process.platform === 'win32') {
      execFile('powershell.exe', ['-NoProfile', '-NonInteractive', '-WindowStyle', 'Hidden', '-Command',
        `(New-Object -ComObject WScript.Shell).SendKeys('^${acao}')`], { windowsHide: true }, cb);
    } else if (process.platform === 'darwin') {
      execFile('osascript', ['-e',
        `tell application "System Events" to keystroke "${acao}" using command down`], cb);
    } else {
      execFile('xdotool', ['key', '--clearmodifiers', `ctrl+${acao}`], cb); // X11
    }
  });
}

class AjudanteWindows {
  constructor() {
    this.morto = false;
    this.buf = '';
    this.fila = [];
    let pronto;
    const prontoP = new Promise((r) => { pronto = r; });
    this.pronto = Promise.race([prontoP, sleep(10000).then(() => false)]);
    const enc = Buffer.from(PS, 'utf16le').toString('base64');
    this.p = spawn('powershell.exe', ['-NoProfile', '-NonInteractive', '-WindowStyle', 'Hidden',
      '-EncodedCommand', enc], { windowsHide: true, stdio: ['pipe', 'pipe', 'ignore'] });
    this.p.stdout.on('data', (d) => {
      this.buf += d.toString();
      let i;
      while ((i = this.buf.indexOf('\n')) >= 0) {
        const linha = this.buf.slice(0, i).trim();
        this.buf = this.buf.slice(i + 1);
        if (linha === 'ready') pronto(true);
        else if (linha === 'ok') { const w = this.fila.shift(); if (w) w.ok(); }
      }
    });
    const fim = () => { this.morto = true; pronto(false); this.fila.splice(0).forEach((w) => w.erro(new Error('ajudante encerrou'))); };
    this.p.on('exit', fim);
    this.p.on('error', fim);
    this.p.stdin.on('error', () => {});
  }

  async enviar(acao) {
    if (!(await this.pronto) || this.morto) throw new Error('ajudante indisponível');
    return new Promise((resolve, reject) => {
      const t = setTimeout(() => reject(new Error('tempo esgotado')), 2500);
      this.fila.push({ ok: () => { clearTimeout(t); resolve(); }, erro: (e) => { clearTimeout(t); reject(e); } });
      this.p.stdin.write(`^${acao}\n`);
    });
  }

  encerrar() {
    this.morto = true;
    try { this.p.stdin.end(); this.p.kill(); } catch { /* já encerrou */ }
  }
}

function criarEnviador() {
  let h = null;
  if (process.platform === 'win32') {
    try { h = new AjudanteWindows(); } catch { h = null; }
  }
  return {
    async enviar(acao) {
      if (h && !h.morto) {
        try { await h.enviar(acao); return; } catch { h.encerrar(); }
      }
      await execTecla(acao);
    },
    // true quando o ajudante cuida de esperar as teclas do atalho serem soltas
    get residente() { return !!(h && !h.morto); },
    encerrar() { if (h) h.encerrar(); },
  };
}

module.exports = { criarEnviador };
