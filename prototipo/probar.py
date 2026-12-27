#!/usr/bin/env python3
"""Comprueba la tabla de prototipo/ENCARGO.md a traves de `volcar` real."""
import os
import sys
import tempfile

import evaluar

# (texto, pulgar del espacio, valores esperados)
CASOS = [
    ("de", "RT", {"G": 2, "A": 2, "B": 1, "T": 0, "sfb": 1, "alt": 0}),
    ("ee", "RT", {"G": 2, "A": 2, "B": 1, "T": 0, "skb": 1, "sfb": 0}),
    ("eoe", "RT", {"G": 3, "A": 3, "B": 2, "T": 1, "sfs1_igual": 1, "alt": 2}),
    ("doe", "RT", {"G": 3, "A": 3, "B": 2, "T": 1, "sfs1_distinto": 1}),
    ("sdf", "RT", {"G": 3, "A": 3, "B": 2, "T": 1, "roll_dentro2": 2, "roll_fuera2": 0}),
    ("fds", "RT", {"G": 3, "A": 3, "B": 2, "T": 1, "roll_dentro2": 0, "roll_fuera2": 2}),
    ("sfd", "RT", {"G": 3, "A": 3, "B": 2, "T": 1, "redirect": 1,
                   "roll_dentro2": 1, "roll_fuera2": 1}),
    ("Ab", "RT", {"G": 2, "A": 3, "B": 2, "T": 1, "alt": 1, "misma_mano": 1, "sfb": 0}),
    ("a b", "RT", {"G": 3, "A": 3, "B": 2, "T": 1, "alt": 2}),
    ("a b", "LT", {"G": 3, "A": 3, "B": 2, "T": 1, "alt": 0}),
    ("á", "RT", {"G": 1, "A": 2, "B": 1, "T": 0, "alt": 1}),
    ("Él", "RT", {"G": 2, "A": 4, "B": 3, "T": 2, "sfb": 1, "alt": 2}),
    ("a«b", "RT", {"N": 3, "G": 2, "A": 2, "B": 0, "T": 0, "alt": None,
                   "inaccesibles": {"«": 1}}),
    ("¨", "RT", {"G": 1, "A": 3, "B": 2, "T": 1, "alt": 1, "misma_mano": 1}),
    # Fuera de la tabla: el fin de linea es Boundary.
    ("a\r\nb", "RT", {"N": 2, "G": 2, "B": 0, "alt": None}),
]


def medir(texto, pulgar):
    with tempfile.TemporaryDirectory() as carpeta:
        ruta = os.path.join(carpeta, "caso.txt")
        with open(ruta, "w", encoding="utf-8", newline="") as archivo:
            archivo.write(texto)
        return evaluar.evaluar(evaluar.volcar(ruta), pulgar)


def main():
    fallos = 0
    for texto, pulgar, esperado in CASOS:
        resultado = medir(texto, pulgar)
        malos = {
            clave: (valor, resultado.get(clave, "ausente"))
            for clave, valor in esperado.items()
            if resultado.get(clave, "ausente") != valor
        }
        fallos += bool(malos)
        detalle = f"  (esperado, obtenido): {malos}" if malos else ""
        print(f"{'FALLO' if malos else 'OK'} {texto!r} {pulgar}{detalle}")
    # Fuera de la tabla: la variante sin_inicio.
    obtenido = evaluar.sin_inicio("El uno dos\r\nsolo\r\n  a b c d\n")
    bien = obtenido == "dos\r\n\r\nc d\n"
    fallos += not bien
    print(f"{'OK' if bien else 'FALLO'} sin_inicio" + ("" if bien else f" {obtenido!r}"))
    total = len(CASOS) + 1
    print(f"{total - fallos}/{total} casos correctos")
    return 1 if fallos else 0


if __name__ == "__main__":
    sys.exit(main())
