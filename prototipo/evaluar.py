#!/usr/bin/env python3
"""PROTOTIPO DESECHABLE (Q51): metricas basicas calculadas solo desde n1, n2 y n3."""
import json
import os
import re
import subprocess
import sys
import tempfile
import unicodedata
from collections import Counter

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.dirname(AQUI)

with open(os.path.join(AQUI, "teclas.json"), encoding="utf-8") as _archivo:
    TECLAS = json.load(_archivo)

DEDO = {tecla["id"]: tecla["dedo"] for tecla in TECLAS}


def volcar(ruta):
    """Conteos de un archivo, obtenidos con el ejemplo `volcar`."""
    orden = ["cargo", "run", "--release", "--quiet", "--example", "volcar", "--"]
    salida = subprocess.run(
        orden + [os.path.abspath(ruta)], cwd=RAIZ, check=True, stdout=subprocess.PIPE
    )
    return json.loads(salida.stdout)


def _rutas_de_teclas():
    """Grafemas emitidos por una sola tecla, con o sin modificador."""
    rutas, muertas = {}, {}
    mano = {tecla["id"]: tecla["dedo"][0] for tecla in TECLAS if tecla["dedo"]}
    for tecla in TECLAS:
        if tecla["tipo"] != "caracter":
            continue
        ident = tecla["id"]
        opuesto = "shift_i" if mano[ident] == "R" else "shift_d"
        for nivel, previas in (("base", ()), ("shift", (opuesto,)), ("altgr", ("altgr",))):
            signo = tecla[nivel]
            if signo is None:
                continue
            destino = muertas if nivel in tecla["muertas"] else rutas
            if signo in destino:
                raise ValueError(f"dos rutas para {signo!r}")
            destino[signo] = previas + (ident,)
    return rutas, muertas


# Marca combinante de NFD -> signo de la tecla muerta.
MARCAS = {"\u0301": "´", "\u0308": "¨", "\u0302": "^", "\u0300": "`"}


def _rutas():
    rutas, muertas = _rutas_de_teclas()
    for signo, muerta in muertas.items():
        rutas[signo] = muerta + rutas[" "]
    for marca, signo in MARCAS.items():
        for base in "aeiouyAEIOUY":
            if base in "yY" and signo != "´":
                continue
            compuesto = unicodedata.normalize("NFC", base + marca)
            if unicodedata.normalize("NFD", compuesto) == base + marca:
                rutas[compuesto] = muertas[signo] + rutas[base]
    return rutas


RUTAS = _rutas()


RANGO = {"P": 0, "R": 1, "M": 2, "I": 3, "T": 4}


def _ventanas(n1, n2, n3, k):
    """Ventanas fisicas de k=2 o 3 activaciones: (teclas, conteo), solo desde los conteos."""
    # Internas a una ruta.
    for g, c in n1.items():
        ruta = RUTAS.get(g, ())
        for i in range(len(ruta) - k + 1):
            yield ruta[i : i + k], c
    # Con una union: empiezan en g y terminan en h.
    for (g, h), c in n2.items():
        if g in RUTAS and h in RUTAS:
            primera, junta = len(RUTAS[g]), RUTAS[g] + RUTAS[h]
            for i in range(max(0, primera - k + 1), primera):
                if i + k <= len(junta):
                    yield junta[i : i + k], c
    # Con dos uniones: solo si la ruta central es de una activacion.
    if k == 3:
        for (g, h, j), c in n3.items():
            if g in RUTAS and h in RUTAS and j in RUTAS and len(RUTAS[h]) == 1:
                yield (RUTAS[g][-1], RUTAS[h][0], RUTAS[j][0]), c


def evaluar(conteos, pulgar):
    """Metricas de los conteos con el espacio en el pulgar `pulgar` (RT o LT)."""
    dedo = dict(DEDO, espacio=pulgar)
    n1, n2, n3 = (
        {tuple(g) if k > 1 else g[0]: c for g, c in conteos[f"n{k}"]} for k in (1, 2, 3)
    )
    m = dict.fromkeys(
        ("sfb", "skb", "alt", "misma_mano", "sfs1_igual", "sfs1_distinto",
         "roll_dentro2", "roll_fuera2", "redirect"), 0
    )
    B = T = 0
    for (p1, p2), c in _ventanas(n1, n2, n3, 2):
        f1, f2 = dedo[p1], dedo[p2]
        misma = f1[0] == f2[0]
        B += c
        m["sfb"] += c * (f1 == f2 and p1 != p2)
        m["skb"] += c * (p1 == p2)
        m["alt"] += c * (not misma)
        m["misma_mano"] += c * misma
        m["roll_dentro2"] += c * (misma and RANGO[f1[1]] < RANGO[f2[1]])
        m["roll_fuera2"] += c * (misma and RANGO[f1[1]] > RANGO[f2[1]])
    for (p1, p2, p3), c in _ventanas(n1, n2, n3, 3):
        f1, f2, f3 = dedo[p1], dedo[p2], dedo[p3]
        T += c
        m["sfs1_igual"] += c * (f1 == f3 and p1 == p3)
        m["sfs1_distinto"] += c * (f1 == f3 and p1 != p3)
        cambio = (RANGO[f2[1]] - RANGO[f1[1]]) * (RANGO[f3[1]] - RANGO[f2[1]])
        m["redirect"] += c * (f1[0] == f2[0] == f3[0] and cambio < 0)
    # Sin denominador, la metrica es indefinida: null, nunca cero.
    for claves, total in (
        (("sfb", "skb", "alt", "misma_mano", "roll_dentro2", "roll_fuera2"), B),
        (("sfs1_igual", "sfs1_distinto", "redirect"), T),
    ):
        if not total:
            m.update(dict.fromkeys(claves))
    por_tecla = {t["id"]: 0 for t in TECLAS if t["tipo"] != "sin_uso"}
    por_dedo = dict.fromkeys(("LP", "LR", "LM", "LI", "LT", "RT", "RI", "RM", "RR", "RP"), 0)
    for g, c in n1.items():
        for tecla in RUTAS.get(g, ()):
            por_tecla[tecla] += c
            por_dedo[dedo[tecla]] += c
    sfb_pares = Counter()
    for (p1, p2), c in _ventanas(n1, n2, n3, 2):
        if dedo[p1] == dedo[p2] and p1 != p2:
            sfb_pares[f"{p1} {p2}"] += c
    G = sum(c for g, c in n1.items() if g in RUTAS)
    A = sum(c * len(RUTAS[g]) for g, c in n1.items() if g in RUTAS)
    return {
        "N": conteos["N"], "G": G, "A": A, "B": B, "T": T, **m,
        "por_tecla": por_tecla,
        "por_dedo": por_dedo,
        "sfb_pares": dict(sfb_pares.most_common()),
        "inaccesibles": {g: c for g, c in n1.items() if g not in RUTAS},
    }


def sin_inicio(texto):
    """El texto sin las dos primeras palabras de cada linea; conserva los finales de linea."""
    trozos = re.split(r"(\r\n|\r|\n)", texto)
    trozos[::2] = [re.sub(r"^\s*(?:\S+\s*){0,2}", "", linea) for linea in trozos[::2]]
    return "".join(trozos)


def main(argumentos):
    if len(argumentos) != 1:
        sys.exit("uso: evaluar.py CORPUS")
    corpus = argumentos[0]
    with tempfile.TemporaryDirectory() as carpeta:
        recortado = os.path.join(carpeta, "sin_inicio.txt")
        with open(corpus, encoding="utf-8-sig", newline="") as archivo:
            texto = archivo.read()
        with open(recortado, "w", encoding="utf-8", newline="") as archivo:
            archivo.write(sin_inicio(texto))
        resultado = {}
        for variante, ruta in (("completo", corpus), ("sin_inicio", recortado)):
            conteos = volcar(ruta)
            resultado[variante] = {p: evaluar(conteos, p) for p in ("RT", "LT")}
    salida = os.path.join(AQUI, "salida")
    os.makedirs(salida, exist_ok=True)
    destino = os.path.join(salida, "resultado.json")
    with open(destino, "w", encoding="utf-8") as archivo:
        json.dump(resultado, archivo, ensure_ascii=False, indent=1)
    print(destino)


if __name__ == "__main__":
    main(sys.argv[1:])
