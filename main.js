'use strict';
const path = require('path');
const fs = require('fs');
const {
  app, BrowserWindow, globalShortcut, clipboard, Tray, Menu, ipcMain, nativeImage, screen,
} = require('electron');
const { convert, MODES } = require('./src/convert');
const { convertHtml } = require('./src/html');
const { criarEnviador } = require('./src/keys');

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
    count: 'CommandOrControl+Alt+W',
  },
  indicador: true,            // aviso discreto perto do cursor após cada conversão
  metodoAlternativo: false,   // esperas maiores, para programas lentos ou inconsistentes
  manterSiglas: true,         // SIGLAS ficam intactas em Título/Sentença/APA
  palavras: [],               // capitalização própria: ["FedEx", "TRT-16"]
  pontuacaoAutomatica: false, // corrige pontuação junto com Título/Sentença/APA
};
function carregarConfig() {
  try {
    const f = path.join(app.getPath('userData'), 'config.json');
    const user = JSON.parse(fs.readFileSync(f, 'utf8'));
    return { ...PADRAO, ...user, diretos: { ...PADRAO.diretos, ...(user.diretos || {}) } };
  } catch { return PADRAO; }
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// ---- Captura da seleção e colagem ----------------------------------------------
const teclas = criarEnviador();
let cfg = PADRAO;

const opcoes = () => ({
  siglas: cfg.manterSiglas !== false,
  palavras: Array.isArray(cfg.palavras) ? cfg.palavras : [],
  pontuacao: !!cfg.pontuacaoAutomatica,
});
const tempos = () => (cfg.metodoAlternativo
  ? { antes: 300, espera: 1500, colar: 250, restaurar: 700 }
  : { antes: teclas.residente ? 40 : 120, espera: 500, colar: 60, restaurar: 250 });

function lerArea() { return { text: clipboard.readText(), html: clipboard.readHTML() }; }
function restaurarArea(a) {
  if (a.text || a.html) clipboard.write({ text: a.text, html: a.html || undefined });
  else clipboard.clear();
}

// Copia a seleção atual. Devolve { anterior, texto, html }.
async function capturarSelecao() {
  const t = tempos();
  const anterior = lerArea();
  clipboard.clear();
  await sleep(t.antes);
  await teclas.enviar('c');
  let texto = '';
  for (let i = 0; i < Math.ceil(t.espera / 40) && !texto; i++) { await sleep(40); texto = clipboard.readText(); }
  return { anterior, texto, html: clipboard.readHTML() };
}

async function colarResultado(cap, modo) {
  const t = tempos();
  const o = opcoes();
  const texto = convert(cap.texto, modo, o);
  const html = /<[a-z]/i.test(cap.html || '') ? convertHtml(cap.html, modo, o) : null;
  if (html) clipboard.write({ text: texto, html });
  else clipboard.writeText(texto);
  await sleep(t.colar);
  await teclas.enviar('v');
  await sleep(t.restaurar);
  restaurarArea(cap.anterior); // texto e HTML; imagem ou outros formatos se perdem (ver README)
  aviso('✓ Convertido', 1100);
}

// Modos que só informam (contar palavras) e não alteram o texto.
function informar(cap, modo) {
  restaurarArea(cap.anterior);
  aviso(convert(cap.texto, modo, opcoes()), 3500, true);
}

// ---- Estado -------------------------------------------------------------------
let tray = null;
let janela = null;
let pendente = null;
let ocupado = false;

// Aviso discreto perto do cursor (não rouba o foco). `forte` ignora a opção "indicador".
function aviso(msg, ms = 1500, forte = false) {
  if (!forte && cfg.indicador === false && !msg.startsWith('Nenhum') && !msg.startsWith('Falha')) return;
  try {
    const pt = screen.getCursorScreenPoint();
    const w = new BrowserWindow({
      width: 420, height: 52, x: pt.x + 14, y: pt.y + 18, frame: false, transparent: true, focusable: false,
      skipTaskbar: true, alwaysOnTop: true, show: false, resizable: false, hasShadow: false,
      webPreferences: { sandbox: true, contextIsolation: true },
    });
    w.setIgnoreMouseEvents(true);
    w.loadFile('toast.html', { hash: encodeURIComponent(msg) });
    w.once('ready-to-show', () => { if (!w.isDestroyed()) w.showInactive(); });
    setTimeout(() => { if (!w.isDestroyed()) w.destroy(); }, ms);
  } catch (e) { console.log('[altercase]', msg, e.message); }
}

async function aplicarDireto(modo) {
  if (ocupado) return;
  ocupado = true;
  try {
    const cap = await capturarSelecao();
    if (!cap.texto) { restaurarArea(cap.anterior); aviso('Nenhum texto selecionado.'); return; }
    if (MODES.find((m) => m.id === modo).action) informar(cap, modo);
    else await colarResultado(cap, modo);
  } catch (e) { aviso(`Falha: ${e.message}`); }
  finally { ocupado = false; }
}

async function abrirPaleta() {
  if (ocupado) return;
  ocupado = true;
  try {
    const cap = await capturarSelecao(); // antes de a paleta roubar o foco
    if (!cap.texto) { restaurarArea(cap.anterior); aviso('Nenhum texto selecionado.'); ocupado = false; return; }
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
    width: 360, height: 620, show: false, frame: false, resizable: false,
    alwaysOnTop: true, skipTaskbar: true, fullscreenable: false,
    webPreferences: { preload: path.join(__dirname, 'preload.js'), contextIsolation: true, sandbox: true },
  });
  janela.loadFile('palette.html');
  janela.on('blur', () => { if (janela.isVisible()) cancelarPaleta(); });
}

function cancelarPaleta() {
  janela.hide();
  if (pendente) restaurarArea(pendente.anterior);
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
    if (cap) {
      if (MODES.find((m) => m.id === modo).action) informar(cap, modo);
      else await colarResultado(cap, modo);
    }
  } catch (e) { aviso(`Falha: ${e.message}`); }
  finally { ocupado = false; }
}

function registrarAtalhos() {
  const falhas = [];
  const reg = (acc, fn) => {
    if (!acc) return;
    if (!globalShortcut.register(acc, fn)) falhas.push(acc);
  };
  reg(cfg.paleta, abrirPaleta);
  for (const [modo, acc] of Object.entries(cfg.diretos)) reg(acc, () => aplicarDireto(modo));
  if (falhas.length) aviso(`Atalhos já em uso por outro programa: ${falhas.join(', ')}`, 6000, true);
}

function criarBandeja() {
  tray = new Tray(nativeImage.createFromPath(path.join(__dirname, 'assets', 'icon.png')).resize({ width: 16, height: 16 }));
  tray.setToolTip('AlterCase');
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
    cfg = carregarConfig();
    criarJanela();
    criarBandeja();
    registrarAtalhos();
    ipcMain.handle('modos', () => MODES.map(({ id, key, label }) => ({ id, key, label })));
    ipcMain.on('escolher', (_e, modo) => { if (MODES.some((m) => m.id === modo)) escolher(modo); });
    ipcMain.on('fechar', cancelarPaleta);
  });
  app.on('will-quit', () => { globalShortcut.unregisterAll(); teclas.encerrar(); });
  app.on('window-all-closed', (e) => e.preventDefault()); // continua na bandeja
}
