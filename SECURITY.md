# Política de segurança

## Versões que recebem correções
Apenas a **versão mais recente** publicada na aba Releases. Atualize antes de relatar um problema.

## Como relatar uma vulnerabilidade
Não abra uma *issue* pública para falhas de segurança.

1. Abra a aba **Security** do repositório e use **Report a vulnerability** (relato privado do GitHub), se estiver disponível.
2. Se essa opção não aparecer, abra uma *issue* pública pedindo apenas um **contato privado**, sem descrever a falha.

Inclua: versão do TweakCase, versão do Windows, passos para reproduzir e o impacto que você vê.
Não há prazo de resposta garantido; este é um projeto mantido por voluntários, e a meta é responder em poucos dias.
Quem relatar de boa-fé e sem prejudicar terceiros será citado nas notas da correção, se desejar.

## O que está no escopo
- Execução de código ou elevação de privilégio a partir do TweakCase ou do instalador.
- Vazamento de texto convertido ou da área de transferência para outro programa, arquivo ou rede por culpa do TweakCase.
- Instalador ou executável adulterado em relação ao código-fonte.
- Falhas na leitura de HTML da área de transferência ou da configuração que travem ou comprometam o programa.
- Falhas na verificação de versão, por exemplo uma resposta manipulada que leve o programa a abrir um endereço fora do projeto ou a travar.

## O que não é vulnerabilidade
- **Alertas de antivírus.** O programa envia teclas, registra atalhos globais e usa a área de transferência, o que antivírus
  observam. Relate-os como *issue* comum, com o nome da detecção e o SHA-256 do arquivo; analisamos e, se for o caso,
  enviamos o arquivo ao fabricante como falso positivo.
- **Programas que registram a área de transferência** (histórico do Windows, gerenciadores). É uma limitação conhecida e
  descrita em [PRIVACY.md](PRIVACY.md).
- Atalhos que colidem com outros programas, ou programas em modo administrador que não recebem as teclas.

## Como verificar o que você baixou
- Cada release traz o **SHA-256** do instalador nas notas. Confira com:
  `Get-FileHash .\TweakCase-Setup-X.Y.Z.exe -Algorithm SHA256`
- Quando houver assinatura digital de código, as propriedades do arquivo mostram a aba **Assinaturas Digitais**, e
  `Get-AuthenticodeSignature` deve informar `Valid`. Hoje os instaladores **não são assinados**, e o Windows mostra um aviso
  de "editor desconhecido".
- Os instaladores são gerados pelo GitHub Actions a partir do código público (`.github/workflows/instalador-windows.yml`),
  e não na máquina do autor.

## Princípios do projeto
- Rede só para a verificação de versão, e só quando o usuário pede (uma consulta HTTPS a `api.github.com`); sem telemetria e sem registros do texto convertido.
- Poucas dependências, com versões travadas em `Cargo.lock`.
- Instalação por usuário, sem exigir administrador.
