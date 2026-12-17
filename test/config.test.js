'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const { PADRAO, normalizar, validar, analisarAtalho } = require('../src/config');

test('padrão é válido', () => {
  assert.deepEqual(validar(normalizar({})), []);
  assert.deepEqual(normalizar(undefined), normalizar(null));
  assert.deepEqual(normalizar([1, 2]), normalizar({}));
});

test('normalizar ignora lixo e mantém o que presta', () => {
  const c = normalizar({
    paleta: ' Alt+F2 ', diretos: { upper: null, camel: 'Ctrl+Alt+C', inexistente: 'Ctrl+Alt+Z', lower: 42 },
    indicador: 'sim', metodoAlternativo: true, palavras: ['FedEx', ' fedex ', '', 'TRT-16', 7],
  });
  assert.equal(c.paleta, 'Alt+F2');
  assert.equal(c.diretos.upper, null);
  assert.equal(c.diretos.camel, 'Ctrl+Alt+C');
  assert.equal(c.diretos.lower, PADRAO.diretos.lower);
  assert.ok(!('inexistente' in c.diretos));
  assert.equal(c.indicador, true); // não-booleano é ignorado
  assert.equal(c.metodoAlternativo, true);
  assert.deepEqual(c.palavras, ['FedEx', 'TRT-16', '7']);
});

test('normalizar não altera o objeto PADRAO', () => {
  const c = normalizar({});
  c.diretos.upper = 'X'; c.palavras.push('x');
  assert.equal(PADRAO.diretos.upper, 'CommandOrControl+Alt+U');
  assert.deepEqual(PADRAO.palavras, []);
});

test('analisarAtalho aceita os válidos', () => {
  for (const a of ['Ctrl+Alt+U', 'CommandOrControl+Shift+Space', 'Alt+F12', 'Super+Alt+1', 'Ctrl+Alt+Up']) {
    assert.equal(analisarAtalho(a).erro, undefined, a);
  }
});

test('analisarAtalho recusa os inválidos', () => {
  for (const a of ['', 'U', 'Shift+U', 'Ctrl+', 'Ctrl+Alt+Foo', 'Hyper+U', 'Ctrl+Alt+F25', null, 5]) {
    assert.ok(analisarAtalho(a).erro, String(a));
  }
});

test('duplicatas são detectadas mesmo com apelidos e ordem diferentes', () => {
  const c = normalizar({ paleta: 'Alt+Ctrl+U', diretos: { upper: 'CommandOrControl+Alt+U' } });
  const e = validar(c);
  assert.equal(e.length, 1);
  assert.equal(e[0].campo, 'upper');
  assert.match(e[0].erro, /mesmo atalho/);
});

test('atalho inválido é reportado com o campo', () => {
  const c = normalizar({ diretos: { kebab: 'K' } });
  assert.deepEqual(validar(c).map((x) => x.campo), ['kebab']);
});
