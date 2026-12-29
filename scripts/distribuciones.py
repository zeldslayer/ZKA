"""Tablas de las distribuciones. Uso: distribuciones.py CARPETA_FUENTES [DESTINO]

CARPETA_FUENTES lleva:
  cldr/                 keyboards/windows de CLDR 43.1 (*.xml)
  us, es, latam         symbols/ de xkeyboard-config
  unicode-license.txt   la licencia de CLDR
  xkb-copyright.txt     la de xkeyboard-config
DESTINO es src/keyboard/letters si no se dice otro. Escribe una tabla por
distribución (id, plain, shift, altgr, shift-altgr) y copia las licencias.
Una celda es un carácter, `dead:M` una tecla muerta, `none:` un nivel que no
escribe ni la mayúscula, y nada si no hay nada o es la mayúscula implícita. La
fila `sin` lista lo que la fuente solo escribe con una muerta y espacio y ZKA
no puede.

No se leen los niveles de Bloq Mayús ni de Ctrl. Lo demás que se deja fuera se
enumera al terminar. No forma parte del producto.
"""
import pathlib
import re
import shutil
import sys
import unicodedata
import xml.etree.ElementTree as ET

CLDR = {
    "latam": "es-419",
    "us-intl": "en-t-k0-windows-extended",
    "uk": "en-GB",
    "french": "fr",
    "german": "de",
    "italian": "it",
    "portuguese": "pt-PT",
    "brazilian": "pt-t-k0-windows-var",
    "dvorak": "en-t-k0-windows-dvorak",
}
XKB = {
    "dvorak-es": ("es", "dvorak"),
    "dvorak-latam": ("latam", "dvorak"),
    "colemak": ("us", "colemak"),
}
LICENSES = {
    "unicode-license.txt": "LICENSE-cldr.txt",
    "xkb-copyright.txt": "LICENSE-xkeyboard-config.txt",
}

# Las teclas de una tabla, en su orden. La barra la pone la forma.
IDS = [f"{row}{at:02}" for row, first, last in
       (("E", 0, 12), ("D", 1, 12), ("C", 1, 12), ("B", 0, 11))
       for at in range(first, last + 1)]
LEVELS = ["plain", "shift", "altgr", "shift-altgr"]
# Las muertas de ZKA.
MARKS = set("´`¨^~¸ˇ°˘˛˙˝¯")

XKB_KEYS = {"TLDE": "E00", "BKSL": "C12", "LSGT": "B00", "SPCE": "A03"}
for index in range(1, 13):
    XKB_KEYS[f"AE{index:02}"] = f"E{index:02}"
    XKB_KEYS[f"AD{index:02}"] = f"D{index:02}"
    XKB_KEYS[f"AC{index:02}"] = f"C{index:02}"
    XKB_KEYS[f"AB{index:02}"] = f"B{index:02}"

# Nombres de símbolo de X que no son su propio carácter.
NAMES = dict(pair.split("=", 1) for pair in """
grave=` asciitilde=~ exclam=! at=@ numbersign=# dollar=$ percent=% asciicircum=^
ampersand=& asterisk=* parenleft=( parenright=) minus=- underscore=_ equal== plus=+
bracketleft=[ bracketright=] braceleft={ braceright=} backslash=\\ bar=| semicolon=;
colon=: apostrophe=' quotedbl=" comma=, period=. less=< greater=> slash=/ question=?
masculine=º ordfeminine=ª degree=° periodcentered=· exclamdown=¡ questiondown=¿
onesuperior=¹ twosuperior=² threesuperior=³ onequarter=¼ onehalf=½ threequarters=¾
oneeighth=⅛ threeeighths=⅜ fiveeighths=⅝ seveneighths=⅞ brokenbar=¦ notsign=¬
cent=¢ sterling=£ yen=¥ currency=¤ EuroSign=€ copyright=© registered=® trademark=™
paragraph=¶ section=§ mu=µ multiply=× division=÷ plusminus=± hyphen=‐ macron=¯
endash=– emdash=— guillemotleft=« guillemotright=» leftsinglequotemark=‘
rightsinglequotemark=’ leftdoublequotemark=“ rightdoublequotemark=”
ntilde=ñ Ntilde=Ñ ccedilla=ç Ccedilla=Ç ssharp=ß ae=æ AE=Æ oe=œ OE=Œ
oslash=ø Oslash=Ø aring=å Aring=Å eth=ð ETH=Ð thorn=þ THORN=Þ eng=ŋ ENG=Ŋ
lstroke=ł Lstroke=Ł dstroke=đ Dstroke=Đ hstroke=ħ Hstroke=Ħ tslash=ŧ Tslash=Ŧ kra=ĸ
aacute=á Aacute=Á eacute=é Eacute=É iacute=í Iacute=Í oacute=ó Oacute=Ó
uacute=ú Uacute=Ú adiaeresis=ä Adiaeresis=Ä odiaeresis=ö Odiaeresis=Ö
udiaeresis=ü Udiaeresis=Ü atilde=ã Atilde=Ã otilde=õ Otilde=Õ
""".split())
NAMES.update(space=" ", nobreakspace="\u00a0")
XKB_DEAD = {
    "grave": "`", "acute": "´", "circumflex": "^", "tilde": "~", "macron": "¯",
    "breve": "˘", "abovedot": "˙", "diaeresis": "¨", "abovering": "°",
    "doubleacute": "˝", "caron": "ˇ", "cedilla": "¸", "ogonek": "˛",
}


def representable(text):
    return (len(text) == 1 and unicodedata.category(text) != "Cc"
            and unicodedata.is_normalized("NFC", text))


def written(text):
    return f"U+{ord(text[0]):04X}" if len(text) == 1 else repr(text)


def unescaped(text):
    return re.sub(r"\\u\{([0-9A-Fa-f]+)\}", lambda m: chr(int(m[1], 16)), text)


def level_of(modifiers):
    """El nivel de un keyMap de CLDR; None si no se lee."""
    if modifiers is None:
        return "plain"
    if modifiers == "shift":
        return "shift"
    first = modifiers.split()[0]
    if first.startswith("altR"):
        return "shift-altgr" if "shift" in first else "altgr"
    if first.startswith(("caps", "ctrl")):
        return None
    sys.exit(f"modificadores desconocidos: {modifiers}")


def cldr(path, omitted):
    root = ET.parse(path).getroot()
    transforms = {unescaped(one.get("from")): unescaped(one.get("to"))
                  for group in root.findall("transforms") for one in group}
    dead = {source[0] for source in transforms}
    cells, lost = {}, []
    for keymap in root.findall("keyMap"):
        level = level_of(keymap.get("modifiers"))
        if level is None:
            continue
        for one in keymap.findall("map"):
            key, text = one.get("iso"), unescaped(one.get("to"))
            if key == "A03":
                if text != " ":
                    omitted.append(f"{key} {level} {written(text)}: la barra la pone la forma")
                continue
            if key not in IDS:
                sys.exit(f"{path.name}: tecla desconocida {key}")
            if text in dead and one.get("transform") != "no":
                mark = {"'": "´", '"': "¨"}.get(text, text)
                if mark not in MARKS:
                    omitted.append(f"{key} {level} {written(text)}: muerta que ZKA no tiene")
                    continue
                spaced = transforms.get(text + " ", mark)
                if spaced != mark and spaced not in lost:
                    lost.append(spaced)
                cells[key, level] = "dead:" + mark
            elif representable(text):
                cells[key, level] = text
            else:
                omitted.append(f"{key} {level} {written(text)}: no es un grafema representable")
    return cells, lost


def keysym(name):
    if len(name) == 1:
        return name
    if re.fullmatch(r"0x100[0-9a-fA-F]{4,5}", name):
        return chr(int(name, 16) - 0x1000000)
    return NAMES.get(name)


def xkb(path, section, omitted):
    source = re.sub(r"//.*", "", path.read_text(encoding="utf-8"))
    start = re.search(rf'xkb_symbols\s+"{section}"\s*\{{', source)
    if not start:
        sys.exit(f"{path.name}: falta {section}")
    body = source[start.end():source.index("\n};", start.end())]
    if re.search(r'include\s+"(?!level3\()', body):
        sys.exit(f"{path.name}({section}): incluye otra distribución")
    cells = {}
    for key, symbols in re.findall(r"key\s*<(\w+)>\s*\{\s*\[([^\]]*)\]", body):
        names = [name.strip() for name in symbols.split(",")]
        for level, name in zip(LEVELS, names):
            where = XKB_KEYS.get(key)
            if where is None:
                omitted.append(f"<{key}> {level} {name}: no es una tecla que escriba")
                continue
            text = keysym(name)
            if name.startswith("dead_"):
                mark = XKB_DEAD.get(name[5:])
                if mark is None:
                    omitted.append(f"{where} {level} {name}: muerta que ZKA no tiene")
                    continue
                cells[where, level] = "dead:" + mark
            elif text is None:
                omitted.append(f"{where} {level} {name}: símbolo desconocido")
            elif where == "A03":
                if text != " ":
                    omitted.append(f"{where} {level} {written(text)}: la barra la pone la forma")
            elif representable(text):
                cells[where, level] = text
            else:
                omitted.append(f"{where} {level} {written(text)}: no es un grafema representable")
    return cells, []


def capital(text):
    """La mayúscula implícita de ZKA: un carácter, otro y uno solo."""
    if text is None or text.startswith("dead:"):
        return None
    upper = text.upper()
    return upper if len(upper) == 1 and upper != text else None


def table(cells, lost):
    lines = ["\t".join(["id", *LEVELS])]
    for key in IDS:
        row = [cells.get((key, level)) for level in LEVELS]
        if not any(row):
            continue
        for below, above in ((0, 1), (2, 3)):
            implied = capital(row[below])
            if implied is not None:
                if row[above] == implied:
                    row[above] = None
                elif row[above] is None:
                    row[above] = "none:"
        lines.append("\t".join([key, *(cell or "" for cell in row)]))
    if lost:
        lines.append("\t".join(["sin", *lost]))
    return "\n".join(lines) + "\n"


def main():
    sources = pathlib.Path(sys.argv[1])
    destination = pathlib.Path(sys.argv[2]) if len(sys.argv) > 2 else (
        pathlib.Path(__file__).resolve().parent.parent / "src/keyboard/letters")
    destination.mkdir(parents=True, exist_ok=True)
    readers = []
    for name, file in CLDR.items():
        file = file if "-t-k0-" in file else f"{file}-t-k0-windows"
        readers.append((name, cldr, (sources / "cldr" / f"{file}.xml",)))
    for name, (file, section) in XKB.items():
        readers.append((name, xkb, (sources / file, section)))
    for name, read, arguments in readers:
        omitted = []
        cells, lost = read(*arguments, omitted)
        (destination / f"{name}.tsv").write_text(table(cells, lost), encoding="utf-8", newline="\n")
        for one in omitted:
            print(f"{name}: omitido {one}")
    for source, name in LICENSES.items():
        shutil.copyfile(sources / source, destination / name)


if __name__ == "__main__":
    main()
