'use strict';
const path = require('path');
const fs = require('fs');
const { execFile } = require('child_process');
const {
  app, BrowserWindow, globalShortcut, clipboard, Tray, Menu, ipcMain, nativeImage, screen,
} = require('electron');
const { convert, MODES } = require('./src/convert');

// ---- Configuração (sobrescrevível em <userData>/config.json) -----------------
const PADRAO = {
  paleta: 'CommandOrControl+Alt+Space',
  // Atalho direto por modo. Use null para desativar um deles.
  diretos: {
    upper: 'CommandOrControl+Alt+U',
    lower: 'CommandOrControl+Alt+L',
    title: 'CommandOrControl+Alt+T',
    sentence: 'CommandOrControl+Alt+S',
    invert: 'CommandOrControl+Alt+I',
  },
};
function carregarConfig() {
  try {
    const f = path.join(app.getPath('userData'), 'config.json');
    const user = JSON.parse(fs.readFileSync(f, 'utf8'));
    return { ...PADRAO, ...user, diretos: { ...PADRAO.diretos, ...(user.diretos || {}) } };
  } catch { return PADRAO; }
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// ---- Enviar Ctrl/Cmd+C e Ctrl/Cmd+V ao aplicativo em foco --------------------
function enviarTecla(acao) { // 'c' | 'v'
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

// Copia a seleção atual. Devolve { anterior, texto }.
async function capturarSelecao() {
  const anterior = clipboard.readText();
  clipboard.writeText('');
  // Os modificadores do atalho podem ainda estar pressionados; pequena folga.
  await sleep(120);
  await enviarTecla('c');
  let texto = '';
  for (let i = 0; i < 12 && !texto; i++) { await sleep(40); texto = clipboard.readText(); }
  return { anterior, texto };
}

async function colarResultado(cap, modo) {
  clipboard.writeText(convert(cap.texto, modo));
  await sleep(60);
  await enviarTecla('v');
  await sleep(250);
  clipboard.writeText(cap.anterior); // restaura (apenas texto; ver README)
}

// ---- Estado -------------------------------------------------------------------
let tray = null;
let janela = null;
let pendente = null;
let ocupado = false;

function aviso(msg) {
  if (tray && process.platform === 'win32') tray.displayBalloon({ title: 'ChangeCase', content: msg });
  else console.log('[changecase]', msg);
}

async function aplicarDireto(modo) {
  if (ocupado) return;
  ocupado = true;
  try {
    const cap = await capturarSelecao();
    if (!cap.texto) { clipboard.writeText(cap.anterior); aviso('Nenhum texto selecionado.'); return; }
    await colarResultado(cap, modo);
  } catch (e) { aviso(`Falha: ${e.message}`); }
  finally { ocupado = false; }
}

async function abrirPaleta() {
  if (ocupado) return;
  ocupado = true;
  try {
    const cap = await capturarSelecao(); // antes de a paleta roubar o foco
    if (!cap.texto) { clipboard.writeText(cap.anterior); aviso('Nenhum texto selecionado.'); ocupado = false; return; }
    pendente = cap;
    const pt = screen.getCursorScreenPoint();
    const area = screen.getDisplayNearestPoint(pt).workArea;
    const [w, h] = janela.getSize();
    janela.setPosition(Math.round(area.x + (area.width - w) / 2), Math.round(area.y + (area.height - h) / 3));
    janela.webContents.send('selecao', cap.texto.slice(0, 80));
    janela.show();
    janela.focus();
  } catch (e) { aviso(`Falha: ${e.message}`); ocupado = false; }
}

function criarJanela() {
  janela = new BrowserWindow({
    width: 340, height: 470, show: false, frame: false, resizable: false,
    alwaysOnTop: true, skipTaskbar: true, fullscreenable: false,
    webPreferences: { preload: path.join(__dirname, 'preload.js'), contextIsolation: true, sandbox: true },
  });
  janela.loadFile('palette.html');
  janela.on('blur', () => { if (janela.isVisible()) cancelarPaleta(); });
}

function cancelarPaleta() {
  janela.hide();
  if (pendente) clipboard.writeText(pendente.anterior);
  pendente = null;
  ocupado = false;
}

async function escolher(modo) {
  const cap = pendente;
  pendente = null;
  janela.hide();
  if (process.platform === 'darwin') app.hide(); // devolve o foco ao app anterior
  try {
    await sleep(200);
    if (cap) await colarResultado(cap, modo);
  } catch (e) { aviso(`Falha: ${e.message}`); }
  finally { ocupado = false; }
}

function registrarAtalhos(cfg) {
  const falhas = [];
  const reg = (acc, fn) => {
    if (!acc) return;
    if (!globalShortcut.register(acc, fn)) falhas.push(acc);
  };
  reg(cfg.paleta, abrirPaleta);
  for (const [modo, acc] of Object.entries(cfg.diretos)) reg(acc, () => aplicarDireto(modo));
  if (falhas.length) aviso(`Atalhos já em uso por outro programa: ${falhas.join(', ')}`);
}

function criarBandeja(cfg) {
  tray = new Tray(nativeImage.createFromPath(path.join(__dirname, 'assets', 'icon.png')).resize({ width: 16, height: 16 }));
  tray.setToolTip('ChangeCase');
  const menu = Menu.buildFromTemplate([
    { label: `Abrir paleta (${cfg.paleta})`, click: abrirPaleta },
    { type: 'separator' },
    {
      label: 'Iniciar com o sistema', type: 'checkbox',
      checked: app.getLoginItemSettings().openAtLogin,
      click: (i) => app.setLoginItemSettings({ openAtLogin: i.checked }),
    },
    { label: 'Sair', role: 'quit' },
  ]);
  tray.setContextMenu(menu);
}

// ---- Ciclo de vida ------------------------------------------------------------
if (!app.requestSingleInstanceLock()) app.quit();
else {
  app.whenReady().then(() => {
    if (process.platform === 'darwin') app.dock.hide();
    const cfg = carregarConfig();
    criarJanela();
    criarBandeja(cfg);
    registrarAtalhos(cfg);
    ipcMain.handle('modos', () => MODES.map(({ id, key, label }) => ({ id, key, label })));
    ipcMain.on('escolher', (_e, modo) => { if (MODES.some((m) => m.id === modo)) escolher(modo); });
    ipcMain.on('fechar', cancelarPaleta);
  });
  app.on('will-quit', () => globalShortcut.unregisterAll());
  app.on('window-all-closed', (e) => e.preventDefault()); // continua na bandeja
}
