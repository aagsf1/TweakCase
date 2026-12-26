#!/usr/bin/env python3
"""Gera data/acentos-ptbr.txt: palavras do português do Brasil que, digitadas sem acento, devem receber acento
(voce -> você, informacao -> informação). O arquivo guarda só a forma acentuada, uma por linha; o programa
deriva a chave sem acento ao carregar.

Fontes (não ficam no repositório; baixe antes de rodar):
  - dicionário VERO (LibreOffice, pt_BR), pacote npm `dictionary-pt` (index.dic e index.aff).
    Licença: LGPL-3.0 ou MPL-2.0, à escolha. Este arquivo é distribuído sob a MPL-2.0.
  - ranking de palavras por frequência: pacote npm `an-array-of-portuguese-words` (words.json, MIT).
    Serve só para escolher as palavras comuns e medir a frequência; a grafia vem do VERO.
Ferramenta: `unmunch` (pacote hunspell-tools).

Uso: python3 tools/gerar_acentos.py PASTA_DICTIONARY_PT WORDS_JSON > data/acentos-ptbr.txt

Regras de seleção, para cada palavra acentuada comum do VERO:
  1. Se a forma sem acento não é palavra, entra (voce, informacao).
  2. Se a forma sem acento também é palavra (esta/está, para/pará), só entra quando a acentuada é muito mais
     frequente: posição da sem acento >= 15x a da acentuada e >= 3000 (historia, publico, musica, apos).
     Pares equilibrados (esta/está, tem/têm, pode/pôde, para/pará) ficam de fora de propósito.
  3. Se duas formas acentuadas diferentes têm a mesma chave sem acento, fica de fora.
  4. EXTRAS: palavras funcionais muito comuns, escolhidas à mão.
  5. EXCLUIR: palavras retiradas à mão, depois de relatos de troca indevida.
"""
import json, re, subprocess, sys, unicodedata

EXTRAS = ["até", "já", "só", "há", "lá", "aí", "então", "também", "não", "você", "vocês", "três", "além", "através",
          "após", "porém", "mês", "pé", "são", "estão", "será", "serão", "irão", "também", "ações", "informações"]

# Palavras que não devem entrar, mesmo que as regras as aceitem (acrescente aqui as trocas indevidas relatadas).
EXCLUIR = set()

def sem_acento(s):
    return "".join(c for c in unicodedata.normalize("NFD", s) if unicodedata.category(c) != "Mn")

def main():
    pasta, words = sys.argv[1], sys.argv[2]
    comuns = json.load(open(words, encoding="utf-8"))
    rank = {w: i + 1 for i, w in enumerate(comuns)}
    comuns_ac = {w for w in comuns if sem_acento(w) != w and re.fullmatch(r"[a-zà-ÿ]+", w)}
    chaves = {sem_acento(w) for w in comuns_ac}
    p = subprocess.Popen(["unmunch", f"{pasta}/index.dic", f"{pasta}/index.aff"], stdout=subprocess.PIPE,
                         stderr=subprocess.DEVNULL)
    validas_ac, validas_sem = set(), set()
    for linha in p.stdout:
        w = linha.decode("utf-8", "replace").rstrip("\n")
        if w in comuns_ac:
            validas_ac.add(w)
        elif w.isascii() and w.islower() and w in chaves:
            validas_sem.add(w)
    cand = {}
    for w in validas_ac:
        cand.setdefault(sem_acento(w), set()).add(unicodedata.normalize("NFC", w))
    saida = set()
    for k, v in cand.items():
        if len(k) < 2 or len(v) > 1:
            continue
        w = next(iter(v))
        if k in validas_sem:
            ra, rs = rank.get(w), rank.get(k)
            if not (ra and rs and rs >= 3000 and rs >= 15 * ra):
                continue
        saida.add(w)
    saida.update(EXTRAS)
    saida -= EXCLUIR
    print("# Palavras do TweakCase para a correção de acentuação (português do Brasil), uma por linha.")
    print("# Derivada do dicionário VERO (LibreOffice), Copyright (C) 2006-2013 Raimundo Santos Moura e equipe,")
    print("# licenciado sob LGPL-3.0 ou MPL-2.0; este arquivo é distribuído sob a MPL-2.0 (veja LICENCAS-TERCEIROS.txt).")
    print("# Palavras comuns escolhidas com a lista `an-array-of-portuguese-words` (MIT). Gerado por tools/gerar_acentos.py.")
    for w in sorted(saida):
        print(w)

if __name__ == "__main__":
    main()
