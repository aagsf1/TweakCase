# ChangeCase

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
3. Atalhos diretos: `Ctrl+Alt+U` MAIÚSCULAS, `L` minúsculas, `T` Título, `S` Sentença, `I` inverter.

No macOS, `CommandOrControl` é Cmd.

## Modos
MAIÚSCULAS, minúsculas, Título (preposições do português ficam minúsculas), Sentença, iNVERTER, aLtErNaDa,
camelCase, PascalCase, snake_case, kebab-case, CONSTANT_CASE e Remover acentos.

## Configuração
Crie `config.json` na pasta de dados do app (`%APPDATA%/ChangeCase` no Windows) para trocar atalhos:

```json
{ "paleta": "CommandOrControl+Shift+Space", "diretos": { "upper": "CommandOrControl+Alt+K", "invert": null } }
```
`null` desativa o atalho.

## Como funciona e limitações
O app envia Ctrl/Cmd+C, lê a área de transferência, converte, cola com Ctrl/Cmd+V e restaura o texto anterior.

- **A área de transferência é restaurada só como texto.** Imagem ou conteúdo formatado que estivesse nela se perde.
- **Windows:** usa PowerShell (`SendKeys`); há ~0,3 s de latência. Em teclado ABNT2, Ctrl+Alt equivale a AltGr e pode
  colidir com caracteres digitados; troque os atalhos no `config.json` se notar isso.
- **macOS:** exige permissão de Acessibilidade para o app (Ajustes > Privacidade e Segurança).
- **Linux:** requer `xdotool` e sessão X11 (não funciona em Wayland puro).
- Aplicativos que rodam como administrador não recebem teclas de um processo comum no Windows.
- Se outro programa já usa o atalho, o app avisa e ignora aquele registro.
- Nada é enviado à rede.
