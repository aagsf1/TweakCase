'use strict';
// Lógica pura de conversão, sem dependência de Electron (testável com `node --test`).

// Palavras que ficam em minúscula no modo Título (português), exceto no início.
const PEQUENAS = new Set([
  'a', 'o', 'as', 'os', 'um', 'uma', 'ao', 'aos', 'à', 'às',
  'de', 'da', 'do', 'das', 'dos', 'em', 'na', 'no', 'nas', 'nos',
  'e', 'ou', 'para', 'pra', 'por', 'pelo', 'pela', 'com', 'sem', 'sob', 'sobre',
]);

// APA (inglês): artigos, conjunções e preposições de até 3 letras ficam minúsculos.
const APA_MENORES = new Set([
  'a', 'an', 'the', 'and', 'but', 'or', 'for', 'nor', 'as', 'at', 'by', 'in', 'of',
  'off', 'on', 'per', 'to', 'up', 'via',
]);

const up = (s) => s.toLocaleUpperCase('pt-BR');
const low = (s) => s.toLocaleLowerCase('pt-BR');
const cap = (s) => (s ? up(s[0]) + low(s.slice(1)) : s);

const WORD = /\p{L}[\p{L}\p{M}'’]*/gu;
const isSigla = (w) => /^\p{Lu}{2,}$/u.test(w);
// Só trata como sigla se o texto também tiver minúsculas; um texto todo em
// maiúsculas é convertido por inteiro (senão nada mudaria).
const manterSiglas = (t, o) => !!o.siglas && /\p{Ll}/u.test(t);

// Separa em palavras: quebra em não-letras/dígitos e em fronteiras camelCase.
function palavras(t) {
  return t
    .replace(/(\p{Ll}|\p{N})(\p{Lu})/gu, '$1 $2')
    .replace(/(\p{Lu})(\p{Lu}\p{Ll})/gu, '$1 $2')
    .split(/[^\p{L}\p{N}]+/u)
    .filter(Boolean);
}

function titulo(t, o) {
  const manter = manterSiglas(t, o);
  let primeira = true;
  return t.replace(WORD, (w) => {
    let r;
    if (manter && isSigla(w)) r = w;
    else {
      const l = low(w);
      r = !primeira && PEQUENAS.has(l) ? l : cap(l);
    }
    primeira = false;
    return r;
  });
}

function apa(t, o) {
  const manter = manterSiglas(t, o);
  let primeira = true;
  const r = t.replace(WORD, (w, off, str) => {
    if (manter && isSigla(w)) { primeira = false; return w; }
    const l = low(w);
    const forca = primeira || str[off - 1] === '-' || /[:.?!—–]\s*$/u.test(str.slice(Math.max(0, off - 4), off));
    primeira = false;
    return !forca && APA_MENORES.has(l) ? l : cap(l);
  });
  // A última palavra também é capitalizada.
  return r.replace(/(\p{L}[\p{L}\p{M}'’]*)([^\p{L}]*)$/u, (m, w, resto) =>
    (manter && isSigla(w) ? w : up(w[0]) + w.slice(1)) + resto);
}

function sentenca(t, o) {
  const manter = manterSiglas(t, o);
  const baixo = t.replace(WORD, (w) => (manter && isSigla(w) ? w : low(w)));
  return baixo.replace(/(^|[.!?…]\s+|\n\s*)(\p{L})/gu, (_, pre, l) => pre + up(l));
}

// Palavras com capitalização própria (FedEx, TRT-16...). Usadas em Título/Sentença/APA.
function aplicarPalavras(t, lista) {
  const ps = (lista || []).map((s) => String(s).trim()).filter(Boolean).sort((a, b) => b.length - a.length);
  if (!ps.length) return t;
  const esc = ps.map((s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'));
  const re = new RegExp(`(?<![\\p{L}\\p{N}_])(${esc.join('|')})(?![\\p{L}\\p{N}_])`, 'giu');
  return t.replace(re, (m) => ps.find((p) => low(p) === low(m)) || m);
}

function inverter(t) {
  return Array.from(t, (c) => (c === up(c) ? low(c) : up(c))).join('');
}

function alternar(t) {
  let i = 0;
  return Array.from(t, (c) => {
    if (!/\p{L}/u.test(c)) return c;
    return i++ % 2 === 0 ? low(c) : up(c);
  }).join('');
}

function semAcentos(t) {
  return t.normalize('NFD').replace(/\p{M}/gu, '').normalize('NFC');
}

// Espaços: remove sobras no fim da linha e espaços duplicados no meio (mantém recuo).
function espacos(t) {
  return t
    .replace(/[ \t\u00a0]+$/gmu, '')
    .replace(/(?<=\S)[ \t\u00a0]{2,}(?=\S)/gu, ' ');
}

// Pontuação do português. Conservadora: não mexe em URLs nem e-mails.
function pontuacao(t) {
  const corrige = (s) => s
    .replace(/[ \t]+([,;:!?)\]])/gu, '$1')
    .replace(/([(\[])[ \t]+/gu, '$1')
    .replace(/,{2,}/g, ',')
    .replace(/;{2,}/g, ';')
    .replace(/([?!])\.(?!\.)/g, '$1')
    .replace(/([,;])(?=\p{L})/gu, '$1 ')
    .replace(/(?<=\p{L}):(?=\p{L})/gu, ': ');
  return espacos(t)
    .split(/(https?:\/\/\S+|www\.\S+|\S+@\S+\.\S+)/giu)
    .map((p, i) => (i % 2 ? p : corrige(p)))
    .join('');
}

// Sobrescrito e subscrito via caracteres Unicode (nem toda fonte tem todos).
const SUP_DE = '0123456789+-=()abcdefghijklmnoprstuvwxyzABDEGHIJKLMNOPRTUVW';
const SUP_PARA = '⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁼⁽⁾ᵃᵇᶜᵈᵉᶠᵍʰⁱʲᵏˡᵐⁿᵒᵖʳˢᵗᵘᵛʷˣʸᶻᴬᴮᴰᴱᴳᴴᴵᴶᴷᴸᴹᴺᴼᴾᴿᵀᵁⱽᵂ';
const SUB_DE = '0123456789+-=()aehijklmnoprstuvx';
const SUB_PARA = '₀₁₂₃₄₅₆₇₈₉₊₋₌₍₎ₐₑₕᵢⱼₖₗₘₙₒₚᵣₛₜᵤᵥₓ';
const mapa = (de, para) => new Map(Array.from(de).map((c, i) => [c, Array.from(para)[i]]));
const MAP_SUP = mapa(SUP_DE, SUP_PARA);
const MAP_SUB = mapa(SUB_DE, SUB_PARA);
const MAP_NORMAL = new Map([...MAP_SUP, ...MAP_SUB].map(([a, b]) => [b, a]));
const traduz = (t, m) => Array.from(t, (c) => m.get(c) ?? c).join('');

function contar(t) {
  const n = (t.trim().match(/\S+/g) || []).length;
  const bruto = t.replace(/\r\n/g, '\n');
  const com = Array.from(bruto).length;
  const sem = Array.from(bruto.replace(/\s/gu, '')).length;
  return `${n} ${n === 1 ? 'palavra' : 'palavras'} · ${com} caracteres (${sem} sem espaços)`;
}

const MODES = [
  { id: 'upper',    key: 'U', label: 'MAIÚSCULAS',          fn: (t) => up(t) },
  { id: 'lower',    key: 'L', label: 'minúsculas',          fn: (t) => low(t) },
  { id: 'title',    key: 'T', label: 'Título',              fn: titulo },
  { id: 'sentence', key: 'S', label: 'Sentença',            fn: sentenca },
  { id: 'apa',      key: 'E', label: 'Título APA (inglês)', fn: apa },
  { id: 'invert',   key: 'I', label: 'iNVERTER',            fn: (t) => inverter(t) },
  { id: 'alternate',key: 'A', label: 'aLtErNaDa',           fn: (t) => alternar(t) },
  { id: 'camel',    key: 'C', label: 'camelCase',           fn: (t) => palavras(t).map((w, i) => (i ? cap(w) : low(w))).join('') },
  { id: 'pascal',   key: 'P', label: 'PascalCase',          fn: (t) => palavras(t).map(cap).join('') },
  { id: 'snake',    key: 'N', label: 'snake_case',          fn: (t) => palavras(t).map(low).join('_') },
  { id: 'kebab',    key: 'K', label: 'kebab-case',          fn: (t) => palavras(t).map(low).join('-') },
  { id: 'constant', key: 'O', label: 'CONSTANT_CASE',       fn: (t) => palavras(t).map(up).join('_') },
  { id: 'noaccent', key: 'X', label: 'Remover acentos',     fn: (t) => semAcentos(t) },
  { id: 'spaces',   key: 'R', label: 'Remover espaços extras', fn: (t) => espacos(t) },
  { id: 'punct',    key: 'Q', label: 'Corrigir pontuação',  fn: (t) => pontuacao(t) },
  { id: 'super',    key: 'Y', label: 'Sobrescrito',         fn: (t) => traduz(t, MAP_SUP) },
  { id: 'sub',      key: 'Z', label: 'Subscrito',           fn: (t) => traduz(t, MAP_SUB) },
  { id: 'normal',   key: 'M', label: 'Normalizar sobre/subscrito', fn: (t) => traduz(t, MAP_NORMAL) },
  { id: 'count',    key: 'W', label: 'Contar palavras',     fn: (t) => contar(t), action: true },
];

const COM_PALAVRAS = new Set(['title', 'sentence', 'apa']);

function convert(texto, modeId, opts = {}) {
  const o = { siglas: true, palavras: [], pontuacao: false, ...opts };
  const m = MODES.find((x) => x.id === modeId);
  if (!m) throw new Error(`Modo desconhecido: ${modeId}`);
  let r = m.fn(String(texto), o);
  if (COM_PALAVRAS.has(modeId)) {
    r = aplicarPalavras(r, o.palavras);
    if (o.pontuacao) r = pontuacao(r);
  }
  return r;
}

module.exports = { convert, MODES, contar };
