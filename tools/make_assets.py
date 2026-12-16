#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (900x620): a fachada à noite
com as zonas reais da demo (lidas de `ara885 demo --json`), o projetor
na calçada com o feixe aceso e a tira do storyboard; o GIF toca as
cenas, acendendo e apagando as zonas conforme o storyboard."""
import json
import os
import subprocess

from PIL import Image, ImageDraw, ImageFont

W, H = 900, 620
CEU, PREDIO, BORDA, CALCADA, CREME, AMBAR, CINZA = (
    (11, 22, 38), (42, 51, 72), (72, 89, 122), (26, 36, 54),
    (242, 227, 194), (232, 179, 75), (147, 167, 196))
CORES_CENA = [(232, 179, 75), (46, 158, 143), (226, 112, 58), (127, 178, 229)]


def fonte(tamanho, negrito=False):
    for caminho in ("/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if negrito
                    else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def rgb(hexa):
    return tuple(int(hexa[i:i + 2], 16) for i in (1, 3, 5))


def cena(d, indice_cena=None, pulso=0):
    im = Image.new("RGB", (W, H), CEU)
    dr = ImageDraw.Draw(im, "RGBA")
    for i in range(70):
        dr.ellipse([(i * 173 + 41) % W, (i * 67 + 23) % 240,
                    (i * 173 + 41) % W + 2, (i * 67 + 23) % 240 + 2],
                   fill=(207, 224, 244, 190))
    dr.ellipse([W - 110, 30, W - 64, 76], fill=(233, 226, 200))
    dr.ellipse([W - 124, 22, W - 80, 66], fill=CEU)
    dr.text((36, 26), "PROJEÇÃO MAPEADA · ARA 885", font=fonte(24, True), fill=CREME)
    dr.text((W - 132, 32), "127.0.0.1:8850", font=fonte(14), fill=CINZA, anchor="ra")

    f = d["fachada"]
    base = 452
    escala = min(400 / f["largura_m"], 360 / f["altura_m"])
    pw, ph = f["largura_m"] * escala, f["altura_m"] * escala
    x0, topo = (W - pw) / 2, base - ph
    # vizinhos em silhueta
    for vx, vw, vh in ((52, 110, 220), (W - 162, 104, 270)):
        dr.rectangle([vx, base - vh, vx + vw, base], fill=(14, 26, 44))
        for i in range(15):
            jx, jy = vx + 14 + (i % 3) * 32, base - vh + 18 + (i // 3) * 40
            dr.rectangle([jx, jy, jx + 15, jy + 20],
                         fill=(201, 143, 61) if i % 4 == 0 else (28, 47, 77))
    # feixe do projetor
    proj = (W / 2, 516)
    dr.polygon([proj, (x0, topo), (x0 + pw, topo), (x0 + pw, base), (x0, base)],
               fill=(246, 212, 136, 54 + pulso * 14))
    # prédio e janelas
    dr.rectangle([x0, topo, x0 + pw, base], fill=PREDIO, outline=BORDA, width=2)
    for j in d["janelas"]:
        jx = x0 + j["x"] * escala
        jy = base - (j["y"] + j["altura"]) * escala
        acesa = (j["andar"] * 7 + j["coluna"] * 3) % 5 < 2
        dr.rectangle([jx, jy, jx + j["largura"] * escala, jy + j["altura"] * escala],
                     fill=AMBAR if acesa else (22, 35, 58), outline=CEU)
    # zonas mapeadas (acesas conforme a cena)
    ativa = d["cenas"][indice_cena] if indice_cena is not None else None
    for z in d["zonas"]:
        zx = x0 + z["x"] * escala
        zy = base - (z["y"] + z["altura"]) * escala
        if ativa is None:
            alfa = 140
        elif z["nome"] in ativa["zonas"]:
            alfa = int(70 + 170 * ativa["intensidade_pct"] / 100)
        else:
            alfa = 26
        cor = rgb(z["cor"])
        dr.rectangle([zx, zy, zx + z["largura"] * escala, zy + z["altura"] * escala],
                     fill=cor + (alfa,), outline=cor + (255,), width=2)
        dr.text((zx + 6, zy + 4), z["nome"], font=fonte(12, True), fill=(255, 255, 255))
    # calçada e projetor no chão
    dr.rectangle([0, base, W, 548], fill=CALCADA)
    dr.line([0, base, W, base], fill=BORDA, width=3)
    for i in range(11):
        dr.line([i * 96, base, i * 96 - 34, 548], fill=(18, 28, 46), width=3)
    dr.rounded_rectangle([proj[0] - 48, proj[1] - 24, proj[0] + 48, proj[1] + 24], 8,
                         fill=(17, 22, 31), outline=CINZA, width=2)
    halo = 22 + pulso * 9
    dr.ellipse([proj[0] - halo, proj[1] - halo, proj[0] + halo, proj[1] + halo],
               fill=(246, 212, 136, 60))
    dr.ellipse([proj[0] - 16, proj[1] - 16, proj[0] + 16, proj[1] + 16],
               fill=(246, 212, 136), outline=(17, 22, 31), width=3)
    rotulo = (f"projetor {d['projetor']['lumens']} lm · {d['projetor']['distancia_m']:.0f} m"
              f" · throw {d['projetor']['throw_ratio']}")
    dr.text((proj[0] + 62, proj[1]), rotulo, font=fonte(13), fill=CINZA, anchor="lm")
    legenda = ("o prédio vira tela" if ativa is None else
               f"cena {indice_cena + 1}/{len(d['cenas'])} · {ativa['nome']} "
               f"({ativa['transicao']}, {ativa['intensidade_pct']}%)")
    dr.rounded_rectangle([30, 66, 30 + 12 + len(legenda) * 8, 96], 6,
                         fill=(11, 22, 38, 210), outline=BORDA)
    dr.text((42, 74), legenda, font=fonte(14), fill=CREME)
    # tira do storyboard
    total = d["analise"]["duracao_total_s"]
    tx = 36
    for i, c in enumerate(d["cenas"]):
        tw = (W - 72) * c["duracao_s"] / total
        alfa = 255 if indice_cena in (None, i) else 110
        dr.rounded_rectangle([tx, 560, tx + tw - 6, 602], 4,
                             fill=CORES_CENA[i % len(CORES_CENA)] + (alfa,))
        dr.text((tx + 8, 566), c["nome"], font=fonte(12, True), fill=(11, 22, 38))
        dr.text((tx + 8, 584), f"{c['duracao_s']:.0f}s · {c['transicao']}",
                font=fonte(11), fill=(11, 22, 38))
        tx += tw
    return im


def main():
    raiz = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    saida = subprocess.run([os.path.join(raiz, "bin", "ara885"), "demo", "--json"],
                           capture_output=True, text=True, check=True).stdout
    d = json.loads(saida)
    assets = os.path.join(raiz, "assets")
    os.makedirs(assets, exist_ok=True)
    cena(d, indice_cena=1).save(os.path.join(assets, "print.png"))
    quadros = [cena(d, indice_cena=i // 3, pulso=i % 3) for i in range(12)]
    quadros[0].save(os.path.join(assets, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=420, loop=0)
    print("assets gerados: print.png, demo.gif")


if __name__ == "__main__":
    main()
