# Assinatura de código — rascunho

> **Não publique estes textos antes de a SignPath Foundation aprovar o projeto.** Dizer que os arquivos são assinados
> por ela sem que isso seja verdade seria falso. Este arquivo é só um modelo.

## Texto para o README (depois da aprovação)
> **Política de assinatura de código.**
> Assinatura de código gratuita oferecida por [SignPath.io](https://signpath.io), com certificado da
> [SignPath Foundation](https://signpath.org).
> - Os arquivos assinados são gerados apenas pelo fluxo `.github/workflows/instalador-windows.yml`, a partir do código
>   deste repositório.
> - **Autores e revisores:** *(preencher com os usuários do GitHub)*.
> - **Aprovadores das assinaturas:** *(preencher)*.
> - Privacidade: veja [PRIVACY.md](PRIVACY.md). O programa só usa a rede para verificar atualizações, a pedido do usuário.

## Como ligar a assinatura no fluxo (depois da aprovação)
O fluxo já tem as etapas de assinatura, desligadas por padrão. Elas só rodam quando existirem estas configurações em
*Settings → Secrets and variables → Actions* do repositório:

| Tipo | Nome | Valor |
| --- | --- | --- |
| Variável | `SIGNPATH_ORGANIZATION_ID` | ID da organização, informado pela SignPath |
| Variável | `SIGNPATH_PROJECT_SLUG` | identificador do projeto na SignPath |
| Variável | `SIGNPATH_POLICY_SLUG` | política de assinatura (por exemplo, a de *release*) |
| Segredo | `SIGNPATH_API_TOKEN` | token de API gerado na SignPath |

Na SignPath, crie duas configurações de artefato a partir de `.signpath/artifact-configurations/exe.xml` e
`instalador.xml`, com os identificadores `exe` e `instalador` (o fluxo usa esses nomes). Confira se o esquema XML dos
modelos ainda é o atual.

Depois da primeira assinatura, o fluxo verifica com `Get-AuthenticodeSignature` e **falha** se a assinatura não for
`Valid`.
