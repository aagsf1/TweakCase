# TweakCase

App de bandeja para Windows que converte a caixa do texto selecionado em **qualquer programa**, por atalho global.
Escrito em Rust: o instalador tem cerca de 1 MB. Não coleta dados e só usa a internet quando você pede para verificar atualizações.

> Até a versão 0.4.7 o programa se chamava **AlterCase**. Quem tem o AlterCase instalado pode instalar o TweakCase por cima: o instalador remove o antigo e a configuração é aproveitada.

## Instalar
Baixe o instalador na aba **Releases** e execute. Ele instala só para o seu usuário (não pede administrador) e cria um
atalho no Menu Iniciar. Para atualizar, feche o TweakCase pela bandeja (botão direito → Sair) e instale por cima.
Para remover: *Configurações do Windows → Aplicativos*. A configuração (`%APPDATA%\TweakCase`) é mantida.

Requisito: o **Microsoft Edge WebView2 Runtime**, que já vem no Windows 11 e na maioria dos Windows 10. Ele só é usado
pela paleta e pela janela de configurações; os atalhos diretos funcionam sem ele.

## Uso
1. Selecione texto em qualquer aplicativo.
2. `Ctrl+Shift+P` abre a paleta (tecla do modo, ou ↑↓ + Enter). O texto é substituído no lugar.
3. Atalhos diretos, com `Ctrl+Alt+` + letra: `U` MAIÚSCULAS, `L` minúsculas, `T` Título, `S` Sentença, `I` inverter, `W` contar palavras, `C` snake_case, `K` kebab-case, `A` remover acentos e `Espaço` remover espaços extras. Com `Ctrl+Shift+`: `C` Corrigir pontuação e `A` Corrigir acentuação. Os demais modos ficam na paleta; para dar um atalho direto a eles, use Configurações.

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
remover acentos, corrigir acentuação, sobrescrito/subscrito). Funciona também no Google Docs. Nos demais modos e quando a conversão mudaria o tamanho do texto
(por exemplo "ß" → "SS"), cola-se só texto.

## Configurações
Menu da bandeja → **Configurações…** (ou duplo clique no ícone). Você pode trocar os atalhos de todos os modos
(clique no campo e pressione a combinação; Backspace limpa), iniciar com o sistema, ligar ou desligar o aviso perto do
cursor, manter siglas (TRT, CNJ), corrigir pontuação junto com Título/Sentença, usar o **método alternativo** (esperas
maiores, para programas que convertem de forma inconsistente) e editar a lista de **palavras com capitalização própria**
(FedEx, TRT-16). Em **Sobre**, o botão **Verificar atualizações** (ou o item de mesmo nome no menu da bandeja) consulta o GitHub e avisa se há versão mais nova, com um link para a página de download (pelo menu da bandeja, uma caixa pergunta se deve abrir a página). A consulta só acontece quando você clica; nada é baixado nem instalado sozinho. As mudanças valem na hora. Combinações repetidas ou sem Ctrl/Alt/Windows são recusadas.

Tudo fica em `%APPDATA%\TweakCase\config.json`, que também pode ser editado à mão (o formato é o mesmo das versões 0.1 a 0.3):

```json
{
  "paleta": "CommandOrControl+Shift+P",
  "diretos": { "upper": "CommandOrControl+Alt+K", "invert": null },
  "indicador": true,
  "metodoAlternativo": false,
  "manterSiglas": true,
  "palavras": ["FedEx", "TRT-16", "PJe"],
  "pontuacaoAutomatica": false
}
```

## Corrigir acentuação
O modo **E** recoloca acentos em português do Brasil, sem internet, com uma lista embutida de cerca de 15 mil palavras. Exemplos: `voce nao tem informacao` → `você não tem informação`; `Sao Paulo` → `São Paulo`; `basíca` → `básica` (acento no lugar errado também é corrigido). A caixa é mantida.

O critério é conservador: só troca a palavra quando há uma única forma certa. Ficam como estão os casos que dependem do contexto (esta/está, pode/pôde, tem/têm, para/pará, e/é, pais/país, crase) e verbos comuns que são palavra sem acento (início, dúvida, faça). Também não mexe em URLs, e-mails, caminhos de arquivo, identificadores com `_`, códigos como `x2`, palavras com maiúscula no meio (iPhone) nem siglas de duas letras (SA). A lista foi gerada de forma automática e não passou por revisão palavra a palavra: pode haver omissões e trocas indevidas. Detalhes, limites e como regenerar a lista em [docs/acentuacao.md](docs/acentuacao.md).

## Como funciona e limitações
O app envia Ctrl+C ao programa em foco (pela API `SendInput` do Windows), lê a área de transferência, converte, cola com
Ctrl+V e restaura o que estava nela. Para isso ele usa funções do sistema que antivírus observam com atenção: envio de
teclas, atalhos globais e acesso à área de transferência. O app **só usa a rede quando você clica em "Verificar atualizações"** (uma consulta HTTPS a `api.github.com`, sem enviar texto nem configuração), não grava nada além do `config.json`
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
O TweakCase não coleta dados e só usa a rede para verificar atualizações, a seu pedido. Detalhes em [PRIVACY.md](PRIVACY.md). Licença: [MIT](LICENSE). Bibliotecas de terceiros: [THIRD-PARTY.md](THIRD-PARTY.md). Segurança: [SECURITY.md](SECURITY.md). Histórico de versões: [CHANGELOG.md](CHANGELOG.md).

## Desenvolvimento
```bash
cargo test                     # lógica de conversão, HTML e configuração (roda em qualquer sistema)
cargo build --release          # no Windows: gera target\release\tweakcase.exe
```
O instalador (`installer/tweakcase.nsi`) é gerado com o NSIS; o fluxo completo está em
`.github/workflows/instalador-windows.yml`. As telas (`palette.html`, `settings.html`) são embutidas no executável.
Estrutura: `src/convert.rs`, `src/acentos.rs`, `src/atualizacao.rs`, `src/html.rs` e `src/config.rs` (lógica, sem dependência do sistema) e `src/app/` (Windows; a única consulta de rede, a verificação de versão, está em `src/app/rede.rs`). `data/` guarda a lista de palavras da acentuação; `tools/` guarda os geradores (ícone, licenças, lista de palavras); `winget/` e `docs/` guardam os manifestos e as notas de publicação e assinatura.
A versão anterior, em Electron, está no histórico do Git (commit `7483736`).
