#!/usr/bin/env python3
"""Gera assets/icon.png, assets/icon-bandeja.png e assets/icon.ico (modelo B: diagonal, "T" claro e "t" escuro).

Uso: python3 tools/gerar_icone.py   (precisa do Pillow)
O desenho é geométrico e original, sem fonte. Os tamanhos pequenos (16, 24 e 32 px) usam traços
mais grossos e sem a linha em âmbar, para continuarem legíveis na bandeja do sistema.
"""
import io, os, struct
from PIL import Image, ImageDraw

S = 1024
ESCURO, CLARO, ÂMBAR, BRANCO = (17, 24, 39, 255), (245, 247, 250, 255), (250, 176, 5, 255), (255, 255, 255, 255)
RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets")


def letra_T(d, x, y, w, h, barra, haste, cor):
    d.rectangle((x, y, x + w, y + barra), fill=cor)
    d.rectangle((x + (w - haste) // 2, y, x + (w + haste) // 2, y + h), fill=cor)


def letra_t(d, x, y, w, h, esp, cor):
    xs = x + int(w * 0.22)
    base = y + h
    barra_y = y + int(h * 0.30)
    r = int(esp * 2.1)
    cx, cy = xs + r, base - r
    d.rectangle((xs, y, xs + esp, cy), fill=cor)
    d.rectangle((x, barra_y, x + int(w * 0.80), barra_y + esp), fill=cor)
    d.arc((xs, cy - r, xs + 2 * r, cy + r), 90, 180, fill=cor, width=esp)
    d.rectangle((cx, base - esp, cx + int(esp * 0.9), base), fill=cor)


def desenhar(pequeno=False):
    mascara = Image.new("L", (S, S), 0)
    ImageDraw.Draw(mascara).rounded_rectangle((0, 0, S - 1, S - 1), radius=int(S * 0.22), fill=255)
    placa = Image.new("RGBA", (S, S), CLARO)
    d = ImageDraw.Draw(placa)
    d.polygon([(0, 0), (S, 0), (0, S)], fill=ESCURO)
    if pequeno:
        letra_T(d, 70, 90, 450, 470, 150, 190, BRANCO)
        letra_t(d, 500, 440, 420, 500, 150, ESCURO)
    else:
        letra_T(d, 95, 110, 420, 450, 105, 125, BRANCO)
        letra_t(d, 520, 470, 380, 430, 105, ESCURO)
        d.line([(S, 0), (0, S)], fill=ÂMBAR, width=26)
    saida = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    saida.paste(placa, (0, 0), mascara)
    return saida


def png_bytes(im):
    b = io.BytesIO()
    im.save(b, "PNG", optimize=True)
    return b.getvalue()


def main():
    grande, pequeno = desenhar(False), desenhar(True)
    grande.resize((256, 256), Image.LANCZOS).save(os.path.join(RAIZ, "icon.png"), optimize=True)
    # Ícone da bandeja: versão simplificada em 32 px (o Windows reduz para 16 px, ou usa 32 em telas de alta densidade).
    pequeno.resize((32, 32), Image.LANCZOS).save(os.path.join(RAIZ, "icon-bandeja.png"), optimize=True)
    quadros = []
    for lado in (16, 24, 32, 48, 256):
        origem = pequeno if lado <= 32 else grande
        quadros.append((lado, png_bytes(origem.resize((lado, lado), Image.LANCZOS))))
    cab = struct.pack("<HHH", 0, 1, len(quadros))
    deslocamento = 6 + 16 * len(quadros)
    entradas, dados = b"", b""
    for lado, png in quadros:
        entradas += struct.pack("<BBBBHHII", lado % 256, lado % 256, 0, 0, 1, 32, len(png), deslocamento + len(dados))
        dados += png
    with open(os.path.join(RAIZ, "icon.ico"), "wb") as f:
        f.write(cab + entradas + dados)


if __name__ == "__main__":
    main()
