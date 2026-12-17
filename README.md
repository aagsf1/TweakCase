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

## Configuração
Crie `config.json` na pasta de dados do app (`%APPDATA%/AlterCase` no Windows) para ajustar. Todos os campos são opcionais:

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
- `diretos`: atalho por modo (use o `id` do modo, como `upper`, `title`, `snake`, `punct`, `count`); `null` desativa.
- `indicador`: mostra "✓ Convertido" perto do cursor. Avisos de erro aparecem sempre.
- `metodoAlternativo`: esperas maiores entre copiar, colar e restaurar. Ative se um programa converter de forma inconsistente.
- `manterSiglas`: em Título, Sentença e APA, palavras já em MAIÚSCULAS (TRT, CNJ) ficam como estão. Só vale quando o texto
  também tem minúsculas; um texto todo em maiúsculas é convertido por inteiro. Maiúsculas e minúsculas ignoram esta opção.
- `palavras`: capitalização própria, aplicada em Título, Sentença e APA (não em MAIÚSCULAS/minúsculas).
- `pontuacaoAutomatica`: aplica a correção de pontuação junto com Título, Sentença e APA. Desligada por padrão, porque altera
  mais do que a caixa.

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
