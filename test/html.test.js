'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const { convertHtml } = require('../src/html');

const h = (html, modo, o) => convertHtml(html, modo, o);

test('preserva tags e converte só o texto', () => {
  assert.equal(h('<b>olá</b> <a href="https://X.com/Abc">mundo</a>', 'upper'),
    '<b>OLÁ</b> <a href="https://X.com/Abc">MUNDO</a>');
});

test('sentença atravessa marcações inline e reinicia em blocos', () => {
  assert.equal(h('<p>OLÁ <b>MUNDO</b>. TUDO</p><p>BEM</p>', 'sentence'),
    '<p>Olá <b>mundo</b>. Tudo</p><p>Bem</p>');
});

test('entidades são preservadas', () => {
  assert.equal(h('<p>a &amp; b&nbsp;c &lt;d&gt; &eacute;</p>', 'upper'), null); // entidade desconhecida: recusa
  assert.equal(h('<p>a &amp; b&nbsp;c &lt;d&gt;</p>', 'upper'), '<p>A &amp; B&nbsp;C &lt;D&gt;</p>');
  assert.equal(h('<p>&#231;&#x61;</p>', 'upper'), '<p>ÇA</p>');
});

test('script, style e comentários não são tocados (HTML de área de transferência)', () => {
  const html = '<!--StartFragment--><style>p { color: red }</style><span style="color:red">teste</span><!--EndFragment-->';
  assert.equal(h(html, 'upper'), '<!--StartFragment--><style>p { color: red }</style><span style="color:red">TESTE</span><!--EndFragment-->');
});

test('recusa quando o comprimento muda ou o modo não é seguro', () => {
  assert.equal(h('<b>straße</b>', 'upper'), null); // ß -> SS
  assert.equal(h('<b>olá mundo</b>', 'snake'), null);
  assert.equal(h('<b>a  b</b>', 'spaces'), null);
  assert.equal(h('<img src="x.png">', 'upper'), null);
});

test('título com siglas e palavras próprias em HTML', () => {
  assert.equal(h('<p>o <i>trt-16</i> usa o CNJ</p>', 'title', { palavras: ['TRT-16'] }),
    '<p>O <i>TRT-16</i> Usa o CNJ</p>');
});
