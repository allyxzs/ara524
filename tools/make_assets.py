#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) da saída real da demo."""
import json
import os
import subprocess
import sys

from PIL import Image, ImageDraw, ImageFont

W, H = 820, 460
FUNDO, KRAFT, KRAFT_ESC, PAPEL, TINTA, VERMELHO, VERDE = (
    (69, 56, 38), (200, 160, 106), (179, 137, 79), (255, 250, 240),
    (61, 44, 24), (179, 64, 46), (46, 111, 94))


def fonte(tamanho, negrito=False):
    for caminho in ("/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
                    if negrito else
                    "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def cena(demo, progresso=1.0, carimbo=False):
    """progresso anima as barras de cobertura; carimbo = selo no currículo."""
    im = Image.new("RGB", (W, H), FUNDO)
    d = ImageDraw.Draw(im)
    d.text((W // 2, 32), "ARA 524 — Carreira", font=fonte(30, True),
           fill=(245, 236, 215), anchor="mm")
    d.text((W // 2, 60), "sua pasta de portfólio: currículo, vagas e "
           "entrevistas em ordem", font=fonte(15),
           fill=(221, 208, 174), anchor="mm")
    # aba da pasta + corpo
    d.rounded_rectangle([70, 84, 360, 116], 10, fill=KRAFT,
                        outline=(122, 90, 48), width=3)
    d.rounded_rectangle([60, 108, W - 60, 398], 12, fill=KRAFT,
                        outline=(122, 90, 48), width=3)
    d.rectangle([60, 108, W - 60, 140], fill=KRAFT)
    # etiqueta
    d.rectangle([250, 116, 570, 142], fill=(245, 236, 215),
                outline=(122, 90, 48), width=2)
    d.text((410, 129), "PASTA DE PORTFÓLIO · USO PESSOAL",
           font=fonte(13, True), fill=(122, 74, 43), anchor="mm")
    # divisórias
    x = 86
    for nome in ("Currículo", "Vagas", "Funil", "Entrevista"):
        largura = 26 + len(nome) * 9
        cor = PAPEL if nome == "Vagas" else (227, 200, 150)
        d.rounded_rectangle([x, 150, x + largura, 182], 8, fill=cor,
                            outline=(138, 106, 61), width=2)
        d.text((x + largura // 2, 166), nome, font=fonte(14),
               fill=TINTA, anchor="mm")
        x += largura + 8
    # folha pautada
    d.rectangle([86, 184, W - 86, 384], fill=PAPEL,
                outline=(138, 106, 61), width=2)
    for y in range(212, 384, 26):
        d.line([94, y, W - 94, y], fill=(232, 223, 200), width=2)
    # clipe
    d.rounded_rectangle([W - 150, 168, W - 128, 222], 10,
                        outline=(154, 163, 171), width=5)
    cv = demo["curriculo"]
    d.text((112, 204), f"currículo: nota {str(cv['nota']).replace('.', ',')}/100"
           f" · {cv['itens_quantificados']}/{cv['itens']} itens quantificados",
           font=fonte(16, True), fill=TINTA, anchor="lm")
    # barras de cobertura das vagas (dados reais)
    y = 238
    for v in demo["vagas"]:
        d.text((112, y), v["empresa"], font=fonte(15), fill=TINTA, anchor="lm")
        d.rounded_rectangle([300, y - 9, 620, y + 9], 8,
                            fill=(232, 223, 200), outline=(201, 181, 134))
        largura = 320 * v["cobertura_pct"] / 100 * progresso
        if largura > 4:
            d.rounded_rectangle([300, y - 9, 300 + largura, y + 9], 8,
                                fill=VERDE)
        d.text((632, y), f"{str(v['cobertura_pct']).replace('.', ',')}%",
               font=fonte(15, True), fill=TINTA, anchor="lm")
        y += 34
    if carimbo:
        d.rectangle([486, 348, 698, 380], outline=VERMELHO, width=4)
        d.text((592, 364), "FALTA: PROJETOS", font=fonte(18, True),
               fill=VERMELHO, anchor="mm")
    f = demo["funil"]
    d.text((W // 2, 420),
           f"funil: {f['total']} candidaturas · resposta "
           f"{str(f['taxa_resposta_pct']).replace('.', ',')}% · "
           f"{len(f['follow_ups'])} follow-ups vencidos",
           font=fonte(16, True), fill=(245, 236, 215), anchor="mm")
    d.text((W // 2, 443), "sem vaga “ao vivo”, sem IA fingida · 100% local",
           font=fonte(13), fill=(216, 198, 156), anchor="mm")
    return im


def main():
    raiz = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    saida = subprocess.run([os.path.join(raiz, "bin/ara524"), "demo"],
                           capture_output=True, text=True, check=True)
    demo = json.loads(saida.stdout)
    cena(demo, 1.0, carimbo=True).save(os.path.join(raiz, "assets/print.png"))
    quadros = ([cena(demo, p / 6) for p in range(0, 7)]
               + [cena(demo, 1.0)] * 2
               + [cena(demo, 1.0, carimbo=True)] * 3)
    quadros[0].save(os.path.join(raiz, "assets/demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=420, loop=0)
    print(f"print.png e demo.gif gerados ({len(quadros)} quadros)")


if __name__ == "__main__":
    main()
