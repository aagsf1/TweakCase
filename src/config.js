'use strict';
// Configuração do AlterCase: valores padrão, normalização e validação (sem Electron).
const { MODES } = require('./convert');

const PADRAO = {
  paleta: 'CommandOrControl+Alt+Space',
  // Atalho direto por modo (id do modo -> atalho). null desativa.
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

const BOOLEANOS = ['indicador', 'metodoAlternativo', 'manterSiglas', 'pontuacaoAutomatica'];
const IDS = new Set(MODES.map((m) => m.id));

function copiaPadrao() {
  return { ...PADRAO, diretos: { ...PADRAO.diretos }, palavras: [...PADRAO.palavras] };
}

// Aceita qualquer coisa vinda do config.json ou da janela e devolve uma configuração íntegra.
function normalizar(entrada) {
  const u = entrada && typeof entrada === 'object' && !Array.isArray(entrada) ? entrada : {};
  const cfg = copiaPadrao();
  if (typeof u.paleta === 'string' && u.paleta.trim()) cfg.paleta = u.paleta.trim();
  if (u.diretos && typeof u.diretos === 'object') {
    for (const [id, v] of Object.entries(u.diretos)) {
      if (!IDS.has(id)) continue;
      if (v === null || v === '') cfg.diretos[id] = null;
      else if (typeof v === 'string' && v.trim()) cfg.diretos[id] = v.trim();
    }
  }
  for (const k of BOOLEANOS) if (typeof u[k] === 'boolean') cfg[k] = u[k];
  if (Array.isArray(u.palavras)) {
    const vistos = new Set();
    cfg.palavras = u.palavras.map((s) => String(s).trim()).filter((s) => {
      if (!s || s.length > 100 || vistos.has(s.toLowerCase())) return false;
      vistos.add(s.toLowerCase());
      return true;
    }).slice(0, 500);
  }
  return cfg;
}

const MODIFICADORES = {
  commandorcontrol: 'ctrl', cmdorctrl: 'ctrl', control: 'ctrl', ctrl: 'ctrl',
  command: 'cmd', cmd: 'cmd',
  alt: 'alt', option: 'alt',
  shift: 'shift',
  super: 'super', meta: 'super',
};
const NOMES = new Set(['space', 'tab', 'enter', 'return', 'backspace', 'delete', 'insert', 'home', 'end',
  'pageup', 'pagedown', 'up', 'down', 'left', 'right', 'escape', 'esc', 'plus']);

// Devolve { erro } ou { chave } (forma canônica, para detectar duplicatas).
function analisarAtalho(acc) {
  if (typeof acc !== 'string' || !acc.trim()) return { erro: 'atalho vazio' };
  const partes = acc.split('+').map((p) => p.trim());
  if (partes.some((p) => !p)) return { erro: 'formato inválido' };
  const tecla = partes[partes.length - 1];
  const mods = new Set();
  for (const p of partes.slice(0, -1)) {
    const m = MODIFICADORES[p.toLowerCase()];
    if (!m) return { erro: `modificador desconhecido: ${p}` };
    mods.add(m);
  }
  const t = tecla.toLowerCase();
  const ok = /^[a-z0-9]$/.test(t) || /^f([1-9]|1\d|2[0-4])$/.test(t) || NOMES.has(t);
  if (!ok) return { erro: `tecla inválida: ${tecla}` };
  if (![...mods].some((m) => m !== 'shift')) return { erro: 'inclua Ctrl, Alt ou a tecla Windows/Cmd' };
  return { chave: `${[...mods].sort().join('+')}+${t === 'esc' ? 'escape' : t === 'return' ? 'enter' : t}` };
}

// Lista de problemas: [{ campo, erro }]. Vazia = configuração válida.
function validar(cfg) {
  const erros = [];
  const usados = new Map();
  const confere = (campo, acc) => {
    if (acc === null) return;
    const r = analisarAtalho(acc);
    if (r.erro) { erros.push({ campo, erro: r.erro }); return; }
    if (usados.has(r.chave)) erros.push({ campo, erro: `mesmo atalho de "${usados.get(r.chave)}"` });
    else usados.set(r.chave, campo);
  };
  confere('paleta', cfg.paleta);
  for (const [id, acc] of Object.entries(cfg.diretos)) confere(id, acc);
  return erros;
}

module.exports = { PADRAO, normalizar, validar, analisarAtalho };
