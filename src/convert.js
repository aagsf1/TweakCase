'use strict';
// Lógica pura de conversão, sem dependência de Electron (testável com `node --test`).

// Palavras que ficam em minúscula no modo Título (português), exceto no início.
const PEQUENAS = new Set([
  'a', 'o', 'as', 'os', 'um', 'uma', 'ao', 'aos', 'à', 'às',
  'de', 'da', 'do', 'das', 'dos', 'em', 'na', 'no', 'nas', 'nos',
  'e', 'ou', 'para', 'pra', 'por', 'pelo', 'pela', 'com', 'sem', 'sob', 'sobre',
]);

const up = (s) => s.toLocaleUpperCase('pt-BR');
const low = (s) => s.toLocaleLowerCase('pt-BR');
const cap = (s) => (s ? up(s[0]) + low(s.slice(1)) : s);

// Separa em palavras: quebra em não-letras/dígitos e em fronteiras camelCase.
function palavras(t) {
  return t
    .replace(/(\p{Ll}|\p{N})(\p{Lu})/gu, '$1 $2')
    .replace(/(\p{Lu})(\p{Lu}\p{Ll})/gu, '$1 $2')
    .split(/[^\p{L}\p{N}]+/u)
    .filter(Boolean);
}

function titulo(t) {
  let primeira = true;
  return low(t).replace(/\p{L}[\p{L}\p{M}'’]*/gu, (w) => {
    const r = !primeira && PEQUENAS.has(w) ? w : cap(w);
    primeira = false;
    return r;
  });
}

function sentenca(t) {
  return low(t).replace(/(^|[.!?…]\s+|\n\s*)(\p{L})/gu, (_, pre, l) => pre + up(l));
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

const MODES = [
  { id: 'upper',    key: 'U', label: 'MAIÚSCULAS',        fn: up },
  { id: 'lower',    key: 'L', label: 'minúsculas',        fn: low },
  { id: 'title',    key: 'T', label: 'Título',            fn: titulo },
  { id: 'sentence', key: 'S', label: 'Sentença',          fn: sentenca },
  { id: 'invert',   key: 'I', label: 'iNVERTER',          fn: inverter },
  { id: 'alternate',key: 'A', label: 'aLtErNaDa',         fn: alternar },
  { id: 'camel',    key: 'C', label: 'camelCase',         fn: (t) => palavras(t).map((w, i) => (i ? cap(w) : low(w))).join('') },
  { id: 'pascal',   key: 'P', label: 'PascalCase',        fn: (t) => palavras(t).map(cap).join('') },
  { id: 'snake',    key: 'N', label: 'snake_case',        fn: (t) => palavras(t).map(low).join('_') },
  { id: 'kebab',    key: 'K', label: 'kebab-case',        fn: (t) => palavras(t).map(low).join('-') },
  { id: 'constant', key: 'O', label: 'CONSTANT_CASE',     fn: (t) => palavras(t).map(up).join('_') },
  { id: 'noaccent', key: 'X', label: 'Remover acentos',   fn: semAcentos },
];

function convert(texto, modeId) {
  const m = MODES.find((x) => x.id === modeId);
  if (!m) throw new Error(`Modo desconhecido: ${modeId}`);
  return m.fn(String(texto));
}

module.exports = { convert, MODES };
