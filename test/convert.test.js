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
  assert.equal(c('o TRIBUNAL da região do maranhão', 'title'), 'O Tribunal da Região do Maranhão');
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
  for (const m of MODES) assert.equal(c('', m.id), '');
  assert.throws(() => c('x', 'nao-existe'));
});

test('teclas dos modos são únicas', () => {
  const keys = MODES.map((m) => m.key);
  assert.equal(new Set(keys).size, keys.length);
});
