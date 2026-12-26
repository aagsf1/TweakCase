# Política de privacidade do TweakCase

Última atualização: 26 de dezembro de 2026.

**Resumo:** o TweakCase funciona inteiramente no seu computador. Ele não usa a rede, não tem conta nem cadastro, não
coleta nem envia dados, e não grava o texto que você converte.

## Que dados o programa trata
Para converter a caixa de um texto, o programa precisa tocar em dados seus. Veja quais e por quanto tempo:

| Dado | Para quê | Onde fica |
| --- | --- | --- |
| Texto selecionado por você | Converter e colar de volta | Só na memória e na área de transferência, durante a conversão (menos de 1 segundo, ou até 1,5 s no método alternativo) |
| Conteúdo anterior da área de transferência (texto e HTML) | Restaurá-lo depois da conversão | Só na memória, até ser restaurado |
| Suas configurações (atalhos, opções, lista de palavras próprias) | Lembrar suas preferências | `%APPDATA%\TweakCase\config.json`, no seu computador |
| Opção "iniciar com o sistema" | Abrir o programa ao ligar | Valor `TweakCase` em `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`, só se você ligar a opção |
| Dados do WebView2 (cache da paleta e das configurações) | Exibir essas duas telas | `%LOCALAPPDATA%\TweakCase\webview`, no seu computador |

O programa **não cria arquivos de registro (logs)** com o texto convertido, **não tem telemetria** nem análise de uso, e
**não compartilha nada com terceiros**. As telas da paleta e das configurações são embutidas no próprio executável; não
carregam conteúdo da internet.

## Correção de acentuação
O modo "Corrigir acentuação" consulta uma lista de palavras que já vem dentro do executável. O texto não sai do seu computador e não é enviado a nenhum serviço de dicionário.

## Rede
O código do TweakCase não faz nenhuma conexão de rede. O executável não importa funções de rede do Windows. Esse ponto
pode ser conferido no código-fonte, que é público.

## Componentes de terceiros
- **Microsoft Edge WebView2 Runtime:** é um componente do Windows, usado só para desenhar a paleta e as configurações.
  Ele é mantido pela Microsoft e segue a política de privacidade dela; o TweakCase não controla esse componente.
- **Recursos do Windows que podem registrar a área de transferência:** o histórico da área de transferência (Win+V), a
  sincronização entre dispositivos e programas de gerenciamento de área de transferência podem guardar o texto que passa
  por ela durante a conversão, tanto o original quanto o convertido, porque o TweakCase usa a área de transferência para
  copiar e colar. Se você trata informações sensíveis, desative esses recursos ou não use o TweakCase com esses textos.
  O programa não consegue impedir que eles registrem o conteúdo.

## Seus controles
- Para apagar o que o programa guarda: desinstale-o e apague as pastas `%APPDATA%\TweakCase` e
  `%LOCALAPPDATA%\TweakCase`. A desinstalação remove o valor de "iniciar com o sistema", mas mantém a configuração de
  propósito.
- A qualquer momento, a opção "Iniciar com o sistema" pode ser desligada em Configurações.

## Programas que recebem as teclas
Para copiar e colar, o programa envia as combinações Ctrl+C e Ctrl+V ao programa que está em foco. Ele não lê o que
você digita nem registra teclas; só observa se Ctrl, Alt, Shift e a tecla Windows estão pressionadas, para esperar você
soltá-las antes de enviar o Ctrl+C.

## Mudanças e contato
Se esta política mudar, a data acima será atualizada. Dúvidas ou relatos de problemas: abra uma *issue* no repositório
https://github.com/aagsf1/tweakcase.
