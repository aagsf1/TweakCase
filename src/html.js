'use strict';
// Converte a caixa do texto de um trecho HTML preservando as marcações (negrito, links...).
const { convert } = require('./convert');

// Só modos que preservam o comprimento do texto, para poder devolver cada pedaço ao seu lugar.
const MODOS_SEGUROS = new Set([
  'upper', 'lower', 'title', 'sentence', 'apa', 'invert', 'alternate', 'noaccent', 'super', 'sub', 'normal',
]);
const BLOCO = new Set(['p', 'div', 'br', 'li', 'tr', 'td', 'th', 'ul', 'ol', 'table', 'blockquote', 'pre',
  'section', 'article', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6']);
const ENT = {
  amp: '&', lt: '<', gt: '>', quot: '"', apos: "'", nbsp: '\u00a0', copy: '©', reg: '®',
  ndash: '–', mdash: '—', hellip: '…', laquo: '«', raquo: '»',
};

// Devolve null se houver entidade desconhecida (melhor não arriscar).
function decodifica(s) {
  let ok = true;
  const r = s.replace(/&(#x[0-9a-f]+|#\d+|[a-z][a-z0-9]*);/gi, (m, e) => {
    if (e[0] === '#') {
      const n = e[1].toLowerCase() === 'x' ? parseInt(e.slice(2), 16) : parseInt(e.slice(1), 10);
      try { return String.fromCodePoint(n); } catch { ok = false; return m; }
    }
    const v = ENT[e.toLowerCase()];
    if (v === undefined) { ok = false; return m; }
    return v;
  });
  return ok ? r : null;
}
const codifica = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/\u00a0/g, '&nbsp;');

// Devolve o HTML convertido, ou null se não der para converter com segurança
// (nesse caso quem chama usa só o texto simples).
function convertHtml(html, modeId, opts) {
  if (!MODOS_SEGUROS.has(modeId)) return null;
  const partes = html.split(/(<!--[\s\S]*?-->|<[^>]*>)/);
  const seg = [];
  let ignora = 0;
  for (let i = 0; i < partes.length; i++) {
    const p = partes[i];
    if (i % 2 === 1) {
      const m = /^<\s*(\/?)\s*([a-z][a-z0-9]*)/i.exec(p);
      if (m) {
        const tag = m[2].toLowerCase();
        if (tag === 'script' || tag === 'style') ignora = Math.max(0, ignora + (m[1] ? -1 : 1));
        if (BLOCO.has(tag)) seg.push({ sep: true });
      }
      seg.push({ tag: p });
    } else if (ignora > 0 || p === '') {
      seg.push({ tag: p });
    } else {
      const d = decodifica(p);
      if (d === null) return null;
      seg.push({ txt: d });
    }
  }
  const cheio = seg.map((s) => (s.sep ? '\n' : s.txt ?? '')).join('');
  if (!/\p{L}/u.test(cheio)) return null;
  const res = convert(cheio, modeId, opts);
  if (res.length !== cheio.length) return null;
  let pos = 0;
  return seg.map((s) => {
    if (s.sep) { pos += 1; return ''; }
    if (s.tag !== undefined) return s.tag;
    const pedaco = res.slice(pos, pos + s.txt.length);
    pos += s.txt.length;
    return codifica(pedaco);
  }).join('');
}

module.exports = { convertHtml };
