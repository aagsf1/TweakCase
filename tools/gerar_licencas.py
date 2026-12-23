"""Gera LICENCAS-TERCEIROS.txt com os textos de licença das dependências (alvo Windows MSVC).
Uso (na raiz do repositório, com as dependências já baixadas): python3 tools/gerar_licencas.py"""
import json, os, subprocess, sys, glob

m = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--format-version", "1", "--filter-platform", "x86_64-pc-windows-msvc"]))
usados = {n["id"] for n in m["resolve"]["nodes"]}
pacotes = sorted((p for p in m["packages"] if p["id"] in usados and p["name"] != "tweakcase"),
                 key=lambda p: (p["name"], p["version"]))
import hashlib, re
PADRAO = re.compile(r"^(licen[sc]e|copying|unlicense|notice|copyright)", re.I)
textos = {}   # hash -> (nome do arquivo, texto, [pacotes])
sem = []
for p in pacotes:
    pasta = os.path.dirname(p["manifest_path"])
    arqs = sorted(f for f in os.listdir(pasta) if PADRAO.match(f) and os.path.isfile(os.path.join(pasta, f)))
    rot = f"{p['name']} {p['version']} ({p.get('license') or 'licença não declarada'})"
    if not arqs:
        sem.append(rot)
    for f in arqs:
        t = open(os.path.join(pasta, f), encoding="utf-8", errors="replace").read().strip()
        h = hashlib.sha256(re.sub(r"\s+", " ", t).encode()).hexdigest()
        textos.setdefault(h, (f, t, []))[2].append(rot)
saida = ["Textos de licença das bibliotecas de terceiros usadas pelo TweakCase.",
         "O TweakCase em si é distribuído sob a licença MIT (arquivo LICENSE).",
         "Textos idênticos aparecem uma vez, seguidos da lista de pacotes que os trazem.", ""]
for f, t, pcs in sorted(textos.values(), key=lambda x: (x[2][0])):
    saida += ["=" * 78, "Pacotes: " + "; ".join(sorted(set(pcs))), f"Arquivo: {f}", "=" * 78, t, ""]
if sem:
    saida += ["=" * 78, "Pacotes sem arquivo de licença no código publicado (licença declarada entre parênteses; "
              "veja o repositório de cada um em THIRD-PARTY.md):", "=" * 78] + sorted(set(sem)) + [""]
open("LICENCAS-TERCEIROS.txt", "w", encoding="utf-8", newline="\r\n").write("\n".join(saida))
print(len(pacotes), "pacotes;", len(textos), "textos únicos;", len(set(sem)), "sem arquivo:", "; ".join(sorted(set(sem))))
