'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const { convert, MODES } = require('../src/convert');

const c = convert;

test('maiúsculas e minúsculas com acentos', () => {
  assert.equal(c('ação é São João', 'upper'), 'AÇÃO É SÃO JOÃO');
  assert.equal(c('AÇÃO É SÃO JOÃO', 'lower'), 'ação é são joão');
});

test('ß vira SS em maiúsculas (comportamento Unicode)', () => {
  assert.equal(c('straße', 'upper'), 'STRASSE');
});

test('título respeita palavras pequenas do português', () => {
  assert.equal(c('o TRIBUNAL da região do maranhão', 'title', { siglas: false }), 'O Tribunal da Região do Maranhão');
  assert.equal(c('a casa de papel', 'title'), 'A Casa de Papel');
});

test('sentença capitaliza após ponto, interrogação e quebra de linha', () => {
  assert.equal(c('OLÁ. COMO VAI? BEM!\nOUTRA LINHA', 'sentence'), 'Olá. Como vai? Bem!\nOutra linha');
});

test('inverter e alternar', () => {
  assert.equal(c('Olá Mundo', 'invert'), 'oLÁ mUNDO');
  assert.equal(c('abc def', 'alternate'), 'aBc DeF');
});

test('estilos de programação', () => {
  assert.equal(c('minha variável nova', 'camel'), 'minhaVariávelNova');
  assert.equal(c('minha variável nova', 'pascal'), 'MinhaVariávelNova');
  assert.equal(c('minhaVariavelNova', 'snake'), 'minha_variavel_nova');
  assert.equal(c('Minha Variavel Nova', 'kebab'), 'minha-variavel-nova');
  assert.equal(c('minhaVariavelNova', 'constant'), 'MINHA_VARIAVEL_NOVA');
  assert.equal(c('XMLParser', 'snake'), 'xml_parser');
});

test('remover acentos mantém o resto', () => {
  assert.equal(c('Ação, São João — ñ', 'noaccent'), 'Acao, Sao Joao — n');
});

test('texto vazio e modo inválido', () => {
  for (const m of MODES.filter((x) => !x.action)) assert.equal(c('', m.id), '');
  assert.throws(() => c('x', 'nao-existe'));
});

test('teclas dos modos são únicas', () => {
  const keys = MODES.map((m) => m.key);
  assert.equal(new Set(keys).size, keys.length);
});

test('siglas são mantidas em Título e Sentença quando há minúsculas', () => {
  assert.equal(c('o trt e o CNJ publicaram', 'title'), 'O Trt e o CNJ Publicaram');
  assert.equal(c('o TRT publicou. o CNJ também', 'sentence'), 'O TRT publicou. O CNJ também');
  // texto todo em maiúsculas é convertido por inteiro
  assert.equal(c('O TRIBUNAL DA REGIÃO', 'title'), 'O Tribunal da Região');
  assert.equal(c('o TRT publicou', 'upper'), 'O TRT PUBLICOU');
});

test('palavras próprias valem em Título/Sentença/APA e respeitam fronteiras', () => {
  const o = { palavras: ['FedEx', 'TRT-16', 'PJe'] };
  assert.equal(c('envio pela fedex no trt-16', 'title', o), 'Envio pela FedEx no TRT-16');
  assert.equal(c('o pje é usado. fedexa não muda', 'sentence', o), 'O PJe é usado. Fedexa não muda');
  assert.equal(c('FEDEX', 'lower', o), 'fedex');
});

test('Título APA', () => {
  assert.equal(c('the art of war and peace: a study in contrasts', 'apa'),
    'The Art of War and Peace: A Study in Contrasts');
  assert.equal(c('how to be self-aware with others', 'apa'), 'How to Be Self-Aware With Others');
  assert.equal(c('what is it for', 'apa'), 'What Is It For');
});

test('espaços extras', () => {
  assert.equal(c('um   dois \t tres   \n  recuo  mantido ', 'spaces'), 'um dois tres\n  recuo mantido');
});

test('pontuação em português', () => {
  assert.equal(c('Olá ,mundo ;tudo  bem ?', 'punct'), 'Olá, mundo; tudo bem?');
  assert.equal(c('Veio ontem?.', 'punct'), 'Veio ontem?');
  assert.equal(c('( texto )', 'punct'), '(texto)');
  assert.equal(c('Custa 1,5 e 10:30 em std::vector', 'punct'), 'Custa 1,5 e 10:30 em std::vector');
  assert.equal(c('veja https://x.com/a?q=1,2 e a,b', 'punct'), 'veja https://x.com/a?q=1,2 e a, b');
  assert.equal(c('Espere...', 'punct'), 'Espere...');
});

test('pontuação automática opcional em Título', () => {
  assert.equal(c('olá ,mundo', 'sentence', { pontuacao: true }), 'Olá, mundo');
  assert.equal(c('olá ,mundo', 'sentence'), 'Olá ,mundo');
});

test('sobrescrito, subscrito e normalizar', () => {
  assert.equal(c('x2 + y10', 'super'), 'ˣ² ⁺ ʸ¹⁰');
  assert.equal(c('H2O', 'sub'), 'H₂O');
  assert.equal(c('m² H₂O', 'normal'), 'm2 H2O');
  assert.equal(c(c('a(1)=b', 'super'), 'normal'), 'a(1)=b');
});

test('contar palavras', () => {
  assert.equal(c('um dois  três', 'count'), '3 palavras · 13 caracteres (10 sem espaços)');
  assert.equal(c('oi', 'count'), '1 palavra · 2 caracteres (2 sem espaços)');
  assert.equal(c('', 'count'), '0 palavras · 0 caracteres (0 sem espaços)');
});
