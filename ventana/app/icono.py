#!/usr/bin/env python3
"""Genera el icono de la ventana: una tecla con una Z. Solo biblioteca estándar.

    python3 ventana/app/icono.py      # escribe icons/icon.png e icons/icon.ico
"""
import pathlib
import struct
import zlib

FONDO, CARA, TINTA = (5, 85, 183), (242, 247, 253), (22, 24, 29)


def en_rectangulo(x, y, izquierda, arriba, derecha, abajo, radio):
    dx = max(izquierda + radio - x, 0, x - (derecha - radio))
    dy = max(arriba + radio - y, 0, y - (abajo - radio))
    return dx * dx + dy * dy <= radio * radio


def en_z(x, y):
    arriba = 0.29 <= x <= 0.71 and 0.23 <= y <= 0.32
    abajo = 0.29 <= x <= 0.71 and 0.59 <= y <= 0.68
    diagonal = 0.32 <= y <= 0.59 and abs(x - (0.65 - (y - 0.32) * 0.30 / 0.27)) <= 0.065
    return arriba or abajo or diagonal


def color(x, y):
    """El color de un punto del cuadrado unidad; `None` es transparente."""
    if not en_rectangulo(x, y, 0.03, 0.03, 0.97, 0.97, 0.18):
        return None
    if en_z(x, y):
        return TINTA
    return CARA if en_rectangulo(x, y, 0.15, 0.10, 0.85, 0.81, 0.11) else FONDO


def png(lado, muestras=4):
    filas = bytearray()
    for j in range(lado):
        filas.append(0)
        for i in range(lado):
            vistos = [
                color((i + (a + 0.5) / muestras) / lado, (j + (b + 0.5) / muestras) / lado)
                for a in range(muestras)
                for b in range(muestras)
            ]
            llenos = [c for c in vistos if c]
            medio = [round(sum(c[k] for c in llenos) / len(llenos)) if llenos else 0 for k in range(3)]
            filas.extend([*medio, round(255 * len(llenos) / len(vistos))])

    def trozo(nombre, datos):
        return struct.pack(">I", len(datos)) + nombre + datos + struct.pack(">I", zlib.crc32(nombre + datos))

    cabecera = struct.pack(">IIBBBBB", lado, lado, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + trozo(b"IHDR", cabecera) + trozo(b"IDAT", zlib.compress(bytes(filas), 9)) + trozo(b"IEND", b"")


def ico(lados):
    imagenes = [png(lado) for lado in lados]
    salida = struct.pack("<HHH", 0, 1, len(lados))
    donde = 6 + 16 * len(lados)
    for lado, imagen in zip(lados, imagenes):
        salida += struct.pack("<BBBBHHII", lado % 256, lado % 256, 0, 0, 1, 32, len(imagen), donde)
        donde += len(imagen)
    return salida + b"".join(imagenes)


carpeta = pathlib.Path(__file__).resolve().parent / "icons"
(carpeta / "icon.png").write_bytes(png(256))
(carpeta / "icon.ico").write_bytes(ico([16, 24, 32, 48, 64, 256]))
