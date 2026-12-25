# TweakCase

App de bandeja para Windows que converte a caixa do texto selecionado em **qualquer programa**, por atalho global.
Escrito em Rust: o executável tem cerca de 2,4 MB e o instalador menos de 1 MB.

> Até a versão 0.4.7 o programa se chamava **AlterCase**. Quem tem o AlterCase instalado pode instalar o TweakCase por cima: o instalador remove o antigo e a configuração é aproveitada.

## Instalar
Baixe o instalador na aba **Releases** e execute. Ele instala só para o seu usuário (não pede administrador) e cria um
atalho no Menu Iniciar. Para atualizar, feche o TweakCase pela bandeja (botão direito → Sair) e instale por cima.
Para remover: *Configurações do Windows → Aplicativos*. A configuração (`%APPDATA%\TweakCase`) é mantida.

Requisito: o **Microsoft Edge WebView2 Runtime**, que já vem no Windows 11 e na maioria dos Windows 10. Ele só é usado
pela paleta e pela janela de configurações; os atalhos diretos funcionam sem ele.

## Uso
1. Selecione texto em qualquer aplicativo.
2. `Ctrl+Alt+Espaço` abre a paleta (tecla do modo, ou ↑↓ + Enter). O texto é substituído no lugar.
3. Atalhos diretos: `Ctrl+Alt+U` MAIÚSCULAS, `L` minúsculas, `T` Título, `S` Sentença, `I` inverter, `W` contar palavras.

## Modos
| Tecla | Modo |
| --- | --- |
| U / L | MAIÚSCULAS / minúsculas |
| T | Título (preposições do português ficam minúsculas) |
| S | Sentença |
| I / A | iNVERTER / aLtErNaDa |
| C / P / N / K / O | camelCase / PascalCase / snake_case / kebab-case / CONSTANT_CASE |
| X | Remover acentos |
| E | Corrigir acentuação (português do Brasil): `voce nao tem informacao` → `você não tem informação` (também acento fora do lugar: `basíca` → `básica`). Só corrige quando há uma única forma certa; deixa como estão os casos que dependem do contexto (esta/está, pode/pôde, para/pará, e/é, crase) e não mexe em URLs, e-mails, caminhos e códigos. Usa uma lista de ~15 mil palavras derivada do dicionário VERO (LibreOffice), veja [THIRD-PARTY.md](THIRD-PARTY.md) |
| R | Remover espaços extras (duplicados e no fim da linha; mantém o recuo) |
| Q | Corrigir pontuação (espaço antes de `, ; : ! ?`, falta de espaço após `,` `;` `:`, `?.`, `,,`, espaços dentro de parênteses; não mexe em URLs e e-mails) |
| Y / Z / M | Sobrescrito / Subscrito / Normalizar (caracteres Unicode; nem toda fonte tem todos) |
| W | Contar palavras e caracteres (aviso perto do cursor; não altera o texto) |

## Formatação
Se o programa de origem copia texto formatado (Word, Gmail, navegadores), o TweakCase preserva negrito, links e demais
marcações nos modos que mantêm o tamanho do texto (maiúsculas, minúsculas, Título, Sentença, inverter, alternar,
remover acentos, sobrescrito/subscrito). Nos demais modos e quando a conversão mudaria o tamanho do texto
(por exemplo "ß" → "SS"), cola-se só texto.

## Configurações
Menu da bandeja → **Configurações…** (ou duplo clique no ícone). Você pode trocar os atalhos de todos os modos
(clique no campo e pressione a combinação; Backspace limpa), iniciar com o sistema, ligar ou desligar o aviso perto do
cursor, manter siglas (TRT, CNJ), corrigir pontuação junto com Título/Sentença, usar o **método alternativo** (esperas
maiores, para programas que convertem de forma inconsistente) e editar a lista de **palavras com capitalização própria**
(FedEx, TRT-16). As mudanças valem na hora. Combinações repetidas ou sem Ctrl/Alt/Windows são recusadas.

Tudo fica em `%APPDATA%\TweakCase\config.json`, que também pode ser editado à mão (o formato é o mesmo das versões 0.1 a 0.3):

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

## Como funciona e limitações
O app envia Ctrl+C ao programa em foco (pela API `SendInput` do Windows), lê a área de transferência, converte, cola com
Ctrl+V e restaura o que estava nela. Para isso ele usa funções do sistema que antivírus observam com atenção: envio de
teclas, atalhos globais e acesso à área de transferência. O app **não usa a rede**, não grava nada além do `config.json`
e do valor de "iniciar com o sistema" (`HKCU\...\Run`), e o executável não é assinado digitalmente. Um antivírus pode
marcá-lo mesmo assim; nesse caso, veja o SHA-256 publicado em cada release e confira no VirusTotal antes de decidir.

- **A área de transferência é restaurada só como texto e HTML.** Imagem ou outros formatos que estivessem nela se perdem.
- Antes de enviar Ctrl+C, o app espera você soltar Ctrl/Alt/Shift/Windows (as teclas do atalho).
- Em teclado ABNT2, Ctrl+Alt equivale a AltGr e pode colidir com caracteres digitados; troque os atalhos nas configurações.
- Programas rodando como administrador não recebem teclas de um processo comum.
- Programas que não usam Ctrl+C/Ctrl+V (por exemplo, terminais com Ctrl+Shift+C) não são suportados.
- Se outro programa já usa o atalho (o AnyCase, por exemplo), o app avisa e ignora aquele registro.
- Só existe versão para Windows.

## Privacidade e licença
O TweakCase não usa a rede e não coleta dados. Detalhes em [PRIVACY.md](PRIVACY.md). Licença: [MIT](LICENSE). Bibliotecas de terceiros: [THIRD-PARTY.md](THIRD-PARTY.md). Segurança: [SECURITY.md](SECURITY.md).

## Desenvolvimento
```bash
cargo test                     # lógica de conversão, HTML e configuração (roda em qualquer sistema)
cargo build --release          # no Windows: gera target\release\tweakcase.exe
```
O instalador (`installer/tweakcase.nsi`) é gerado com o NSIS; o fluxo completo está em
`.github/workflows/instalador-windows.yml`. As telas (`palette.html`, `settings.html`) são embutidas no executável.
Estrutura: `src/convert.rs`, `src/html.rs` e `src/config.rs` (lógica, sem dependência do sistema) e `src/app/` (Windows).
A versão anterior, em Electron, está no histórico do Git (commit `7483736`).
