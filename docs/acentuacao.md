# Correção de acentuação (português do Brasil)

Modo `accents` (tecla **E** na paleta). Implementação em `src/acentos.rs`; lista de palavras em `data/acentos-ptbr.txt`.

## O que faz
Procura cada palavra do texto, ignorando os acentos que ela já tem, numa tabela embutida (chave sem acento → forma correta). Se achar e a grafia for diferente, troca. Isso corrige palavras sem acento (`voce` → `você`), com acento incompleto (`informaçao` → `informação`) ou no lugar errado (`basíca` → `básica`). Mantém a caixa: minúscula, Inicial ou MAIÚSCULA; palavras com maiúscula no meio ficam como estão. Preserva espaços, pontuação e quebras de linha, e o número de caracteres (por isso funciona com a formatação HTML).

## O que não faz (de propósito)
- Palavras em que a forma sem acento também é palavra comum e a acentuada não é muito mais frequente: esta/está, pode/pôde, tem/têm, para/pará, e/é, a/à, pais/país, início, dúvida, faça, era.
- Crase e demais regras que dependem da frase.
- Trechos protegidos: endereços (`://`, `www.`), e-mails (`@`), caminhos (`\`), identificadores (`_`), palavras coladas a dígitos (`x2`), siglas em maiúsculas com menos de 3 letras.
- Palavras fora da lista (nomes próprios, termos técnicos raros).

## Riscos conhecidos
- A lista foi montada automaticamente e **não** foi revisada palavra a palavra.
- Como a busca ignora acentos, uma palavra rara e válida com a mesma grafia sem acento de uma palavra da lista seria trocada por ela. Uma regra mais estrita para evitar isso eliminava palavras reais (canção, estação), porque o dicionário traz variantes inexistentes; por isso não foi adotada.
- Ortografia anterior ao Acordo de 1990 (idéia, assembléia) não é tratada.

## Origem e licença da lista
Derivada do dicionário ortográfico **VERO** (pt_BR) do LibreOffice, © 2006–2013 Raimundo Santos Moura e equipe, LGPL-3.0 ou MPL-2.0 à escolha. A lista do TweakCase é distribuída sob a **MPL-2.0** (arquivo `data/acentos-ptbr.txt`); o restante do código é MIT. A frequência das palavras vem do pacote npm `an-array-of-portuguese-words` (MIT). O aviso está em `LICENCAS-TERCEIROS.txt` e em `THIRD-PARTY.md`. Não houve revisão jurídica dessa escolha.

## Como regenerar a lista
Baixe os pacotes npm `dictionary-pt` (4.0.0) e `an-array-of-portuguese-words` (1.2.0), instale `hunspell-tools` (comando `unmunch`) e rode:

```bash
python3 tools/gerar_acentos.py PASTA_DO_DICTIONARY_PT words.json > data/acentos-ptbr.txt
cargo test
```

As regras de seleção estão descritas no cabeçalho do script. Se uma palavra for trocada indevidamente, o caminho mais simples é removê-la de `data/acentos-ptbr.txt` (e acrescentá-la à exclusão no gerador, para não voltar na próxima geração).

## Testes
`tests/acentos.rs` (regras e exemplos) e um teste em `tests/html.rs` (acentuação dentro de HTML, inclusive com a palavra cortada por tags).
