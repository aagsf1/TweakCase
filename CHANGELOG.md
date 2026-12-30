# Histórico de versões

A versão do programa é a do `Cargo.toml` (X.Y.Z). Cada versão nova tem uma release com a tag `vX.Y.Z`; se a versão não mudar, o fluxo não publica outra release.

## 0.7.3 (2026-12-30)

- Novos atalhos padrão. Paleta: `Ctrl+Shift+P`. Diretos: `Ctrl+Alt+` `U`, `L`, `T`, `S`, `I`, `W` (como antes) e agora também `C` (snake_case), `K` (kebab-case), `A` (remover acentos) e `Espaço` (remover espaços extras); `Ctrl+Shift+C` (Corrigir pontuação) e `Ctrl+Shift+A` (Corrigir acentuação).
- Vale só para instalações novas, para o botão de restaurar padrões e para modos que a configuração salva ainda não menciona. Quem já tem atalhos salvos continua com os dele.
- Atenção: `Ctrl+Shift+P` e `Ctrl+Shift+C` são atalhos de navegadores (janela privada, inspecionar elemento) e do VS Code; como são globais, o TweakCase os toma desses programas. Troque em Configurações se isso atrapalhar.

## 0.7.2 (2026-12-30)

- Corrigido: o aviso perto do cursor (por exemplo "Você já usa a versão mais recente") ficava parcialmente fora do monitor quando o cursor estava na borda direita ou inferior da tela, como no menu da bandeja. Agora ele fica sempre dentro da área útil do monitor onde está o cursor, abrindo para a esquerda ou para cima quando falta espaço.

## 0.7.1 (2026-12-30)

- A caixa "Há uma nova versão" aberta pelo menu da bandeja agora aparece em primeiro plano, e não pode mais ficar escondida atrás de outras janelas.
- A data da versão mostrada em Configurações, Sobre, passa a ser a correta (a 0.7.0 mostrava 27/12/2026 em vez de 26/12/2026).

## 0.7.0 (2026-12-26)

- Novo: **Verificar atualizações**. Em Configurações, seção Sobre, e no menu da bandeja. Consulta a última release no GitHub (HTTPS, `api.github.com`) e avisa se há versão mais nova, com um link para a página de download. Só roda quando o usuário clica: não há verificação automática. Nada é baixado nem instalado sozinho.
- A consulta envia só o IP (inerente à conexão) e o User-Agent `TweakCase/versão`; nenhum texto, configuração ou identificador. O endereço da página de download é montado pelo programa a partir de um número de versão validado; a resposta da rede nunca vira endereço.
- Privacidade: antes o programa não tinha nenhum código de rede; agora usa o WinHTTP do Windows nessa consulta. `PRIVACY.md`, `SECURITY.md` e o README foram atualizados. Antivírus podem reagir à mudança.

## 0.6.2 (2026-12-26)

- Instalador: o aviso sobre a falta do WebView2 não aparece mais na instalação silenciosa (`/S`). Antes, sem o WebView2, o instalador ficava esperando um clique mesmo em modo silencioso, o que travaria a instalação pelo Winget. O aviso continua na instalação normal.
- O programa em si não mudou.

## 0.6.1 (2026-12-26)

- Corrigir acentuação: agora também corrige palavras que já têm acento no lugar errado ou incompleto (basíca → básica, informaçao → informação, nâo → não). Antes o modo ignorava qualquer palavra já acentuada.
- Palavras ambíguas (está, pôde, têm, país) e as já corretas continuam como estão.

## 0.6.0 (2026-12-26)

- Novo modo **Corrigir acentuação** (português do Brasil), tecla E na paleta: `voce nao tem informacao` → `você não tem informação`. Funciona offline, com uma lista de ~15 mil palavras embutida (derivada do dicionário VERO do LibreOffice, sob MPL-2.0; aviso em `LICENCAS-TERCEIROS.txt`).
- Critério conservador: só corrige palavras com uma única forma certa. Casos que dependem do contexto (esta/está, pode/pôde, tem/têm, para/pará, e/é, crase) e verbos comuns (início, dúvida, faça) ficam como estão. Não mexe em URLs, e-mails, caminhos, códigos nem em palavras com maiúsculas no meio (iPhone). Siglas de duas letras em maiúsculas (SA) também ficam.
- Mantém maiúsculas e minúsculas (Sao Paulo → São Paulo, SAO PAULO → SÃO PAULO) e a formatação em HTML (Docs, Word, e-mail).
- O modo não tem atalho direto por padrão; para criar um, use Configurações → Atalhos globais.
- Gerador da lista em `tools/gerar_acentos.py`.

## 0.5.2 (2026-12-25)

- Google Docs: o programa avisava "Convertido", mas o texto não mudava. Hipótese: o Docs reconhece o identificador interno (`docs-internal-guid-…`) que ele próprio coloca no HTML ao copiar e, ao colar, usa a cópia interna em vez do HTML convertido. O identificador agora é removido do HTML antes de colar. Se o problema continuar, a próxima alternativa é colar só texto simples no Docs.

## 0.5.1 (2026-12-25)

- Novo ícone do programa: o "T" maiúsculo e o "t" minúsculo separados por uma diagonal. Tamanhos pequenos (16, 24 e 32 px) têm um desenho simplificado, de traços mais grossos, para a bandeja do sistema.
- A bandeja passa a usar um arquivo próprio de 32 px (`assets/icon-bandeja.png`) em vez de reduzir o de 256 px.
- `tools/gerar_icone.py` gera os três arquivos de ícone.

## 0.5.0 (2026-12-23)

- O programa passa a se chamar **TweakCase** (antes, AlterCase). Nova pasta, executável (`tweakcase.exe`), atalho no menu Iniciar e pacote de instalação (`TweakCase-Setup-X.Y.Z.exe`).
- O instalador remove a instalação do AlterCase (arquivos, atalho, registro) e, se ela iniciava com o sistema, liga o mesmo para o TweakCase.
- Na primeira execução, a configuração de `%APPDATA%\AlterCase\config.json` é copiada para `%APPDATA%\TweakCase\config.json`. A pasta antiga não é apagada.
- O repositório muda para `github.com/aagsf1/tweakcase` (o GitHub redireciona o endereço antigo). O identificador do Winget passa a ser `ArySFilho.TweakCase`.
- As versões anteriores (até 0.4.7) continuam publicadas com o nome AlterCase.

## 0.4.7 (2026-12-21)
- Configurações: o "Diagnóstico dos atalhos" virou uma seção própria, antes de "Sobre", que volta a reunir só as informações do projeto.

## 0.4.6 (2026-12-21)
- O modo "Título APA (inglês)" (tecla E) foi removido: o modo "Título" passou a fazer o que o APA fazia. Agora ele capitaliza o início de cada frase (depois de ponto, dois-pontos, ! ou ?) e deixa em minúsculas também as palavras pequenas do inglês (the, of, to…), além das do português. Quem tinha atalho direto salvo para o APA precisa configurá-lo no Título; o arquivo de configuração antigo continua sendo lido normalmente.

## 0.4.5 (2026-12-21)
- Diagnóstico dos atalhos: em Configurações, Sobre, uma tabela mostra se o Windows aceitou cada atalho (com o motivo, se recusou), o último atalho que chegou ao AlterCase e um botão para testar o registro de novo. O menu da bandeja mostra quantos atalhos estão ativos.

## 0.4.4 (2026-12-21)
- O nome do autor (Ary S. Filho) passou a constar no instalador (editor em Aplicativos instalados e propriedades do arquivo), nas propriedades do executável e na seção "Sobre".

## 0.4.3 (2026-12-21)
- Configurações: nova seção "Sobre", com versão, data da versão, licença e links (projeto, versões, privacidade, segurança, licenças de terceiros).

## 0.4.2 (2026-12-21)
- Configurações: cada atalho global ganhou um ícone "?" com um balão que explica o que o modo faz, com exemplo.

## 0.4.1 (2026-12-21)
- Modo Título APA: artigos, preposições e conjunções do português ("de", "para", "no", "e", "o"…) ficam em minúsculas, exceto no início da frase.
- Configurações: removida a dica "(tecla X na paleta)" dos nomes dos modos.
- Instalador e desinstalador encerram o AlterCase se ele estiver aberto.
- Textos de licença das bibliotecas de terceiros incluídos no instalador.
- A tag da release passou a apontar para o commit compilado.

## 0.4.0 (2026-12-17)
- Reescrita completa em Rust (antes, Electron). Sem uso de PowerShell, sem rede.
