# AlterCase

App de bandeja que converte a caixa do texto selecionado em **qualquer programa**, por atalho global.

## Uso

```bash
npm install
npm start          # roda em desenvolvimento
npm test           # testes da lógica de conversão
npm run dist       # gera instalador (NSIS / dmg / AppImage)
```

1. Selecione texto em qualquer aplicativo.
2. `Ctrl+Alt+Espaço` abre a paleta (tecla do modo, ou ↑↓ + Enter). O texto é substituído no lugar.
3. Atalhos diretos: `Ctrl+Alt+U` MAIÚSCULAS, `L` minúsculas, `T` Título, `S` Sentença, `I` inverter, `W` contar palavras.

No macOS, `CommandOrControl` é Cmd.

## Modos
| Tecla | Modo |
| --- | --- |
| U / L | MAIÚSCULAS / minúsculas |
| T | Título (preposições do português ficam minúsculas) |
| S | Sentença |
| E | Título APA (inglês: palavras de até 3 letras como "the", "of", "to" ficam minúsculas) |
| I / A | iNVERTER / aLtErNaDa |
| C / P / N / K / O | camelCase / PascalCase / snake_case / kebab-case / CONSTANT_CASE |
| X | Remover acentos |
| R | Remover espaços extras (duplicados e no fim da linha; mantém o recuo) |
| Q | Corrigir pontuação (espaço antes de `, ; : ! ?`, falta de espaço após `,` `;` `:`, `?.`, `,,`, espaços dentro de parênteses; não mexe em URLs e e-mails) |
| Y / Z / M | Sobrescrito / Subscrito / Normalizar (caracteres Unicode; nem toda fonte tem todos, e letras sem equivalente ficam como estão) |
| W | Contar palavras e caracteres (aviso perto do cursor; não altera o texto) |

## Formatação
Se o programa de origem copia texto formatado (Word, Gmail, navegadores), o AlterCase preserva negrito, links e demais
marcações nos modos que mantêm o tamanho do texto (maiúsculas, minúsculas, Título, Sentença, APA, inverter, alternar,
remover acentos, sobrescrito/subscrito). Nos demais modos (camelCase, espaços, pontuação...) e quando a conversão mudaria o
tamanho do texto (por exemplo "ß" → "SS"), a formatação é perdida e cola-se só texto.

## Configurações
Abra pelo menu da bandeja (**Configurações…**, ou duplo clique no ícone). Abrir o programa de novo também leva até lá.
Pela janela você:

- **Troca os atalhos** de todos os modos e da paleta: clique no campo e pressione a combinação. Backspace ou ✕ limpa.
  Combinações repetidas ou sem Ctrl/Alt/Windows são recusadas, apontando o campo. Se outro programa já usa o atalho
  (o AnyCase, por exemplo), o app avisa ao salvar.
- Liga ou desliga: **iniciar com o sistema**, aviso perto do cursor, **manter siglas**, **correção de pontuação junto com
  Título e Sentença** (desligada por padrão, porque altera mais do que a caixa) e **método alternativo** (esperas maiores,
  para programas que convertem de forma inconsistente).
- Edita a lista de **palavras com capitalização própria** (FedEx, TRT-16, PJe), válidas em Título, Sentença e APA.

As mudanças valem na hora, sem reiniciar. O app já nasce na bandeja, sem janela. Com o atalho global suspenso enquanto a
janela de configurações está em foco, para que você consiga gravar combinações.

Tudo fica em `config.json` na pasta de dados do app (`%APPDATA%/AlterCase` no Windows), que também pode ser editado à mão:

```json
{
  "paleta": "CommandOrControl+Shift+Space",
  "diretos": { "upper": "CommandOrControl+Alt+K", "invert": null },
  "indicador": true,
  "metodoAlternativo": false,
  "manterSiglas": true,
  "palavras": ["FedEx", "TRT-16", "PJe"],
  "pontuacaoAutomatica": false
}
```
Os `id` dos modos usados em `diretos` são: `upper`, `lower`, `title`, `sentence`, `apa`, `invert`, `alternate`, `camel`,
`pascal`, `snake`, `kebab`, `constant`, `noaccent`, `spaces`, `punct`, `super`, `sub`, `normal` e `count`.
Valores inválidos são ignorados e voltam ao padrão.

## Como funciona e limitações
O app envia Ctrl/Cmd+C, lê a área de transferência, converte, cola com Ctrl/Cmd+V e restaura o que estava nela.

- **A área de transferência é restaurada só como texto e HTML.** Imagem ou outros formatos que estivessem nela se perdem.
- **Windows:** usa um PowerShell residente (`SendKeys`) que espera você soltar Ctrl/Alt/Shift/Win antes de enviar a tecla.
  Se ele não iniciar, o app volta a um PowerShell avulso, mais lento. Em teclado ABNT2, Ctrl+Alt equivale a AltGr e pode
  colidir com caracteres digitados; troque os atalhos no `config.json` se notar isso.
- **macOS:** exige permissão de Acessibilidade para o app (Ajustes > Privacidade e Segurança).
- **Linux:** requer `xdotool` e sessão X11 (não funciona em Wayland puro).
- Aplicativos que rodam como administrador não recebem teclas de um processo comum no Windows.
- Programas que não usam Ctrl+C/Ctrl+V (por exemplo, terminais que usam Ctrl+Shift+C) não são suportados.
- Se outro programa já usa o atalho (o AnyCase, por exemplo), o app avisa e ignora aquele registro.
- Nada é enviado à rede.
