"""Reúne las licencias de lo que va dentro de zka.exe: licencias.py DESTINO.txt DESTINO-RUST.html

El segundo son los avisos de la biblioteca estándar, tal como los da Rust.

Falla si una dependencia no tiene texto de licencia o usa una que no se ha revisado.
"""
import json
import pathlib
import re
import shutil
import subprocess
import sys

TARGET = "x86_64-pc-windows-msvc"
REVIEWED = {"MIT", "Apache-2.0", "Zlib", "Unicode-3.0", "Unlicense", "CC0-1.0", "MIT-0"}


def cargo(*arguments):
    return subprocess.run(["cargo", *arguments], check=True, capture_output=True, encoding="utf-8").stdout


tree = cargo("tree", "--locked", "-e", "normal", "--target", TARGET, "--prefix", "none", "--format", "{p}")
# Las macros se ejecutan al compilar y no van en el programa.
COMPILE_ONLY = {"proc-macro2", "quote", "syn", "unicode-ident"}
wanted = {tuple(line.split()[:2]) for line in tree.splitlines() if line and "(proc-macro)" not in line}
wanted = {(name, version) for name, version in wanted if name not in COMPILE_ONLY}
sysroot = subprocess.run(["rustc", "--print", "sysroot"], check=True, capture_output=True, encoding="utf-8").stdout.strip()
shutil.copyfile(pathlib.Path(sysroot, "share/doc/rust/COPYRIGHT-library.html"), sys.argv[2])
packages = json.loads(cargo("metadata", "--locked", "--format-version", "1", "--filter-platform", TARGET))["packages"]
out = [
    "Zeldslayer Keyboard Analyzer (ZKA) incluye el software de terceros que sigue.",
    "Zeldslayer Keyboard Analyzer (ZKA) includes the third-party software below.",
    "",
    "== Rust standard library | MIT OR Apache-2.0",
    "Copyright (c) The Rust Project Contributors. Ver / see LICENCIAS-RUST.html",
    "",
    "== SQLite | public domain",
    "https://www.sqlite.org/copyright.html",
    "",
]
texts = {}
for package in sorted(packages, key=lambda package: (package["name"], package["version"])):
    name, version = package["name"], package["version"]
    if (name, "v" + version) not in wanted or package["source"] is None:
        continue
    names = set(re.split(r"\s+OR\s+|\s+AND\s+|/|[()]", package["license"])) - {""}
    if unknown := {license.strip() for license in names} - REVIEWED:
        sys.exit(f"licencia sin revisar en {name} {version}: {unknown}")
    folder = pathlib.Path(package["manifest_path"]).parent
    files = [path for path in sorted(folder.iterdir()) if re.match(r"(licen[cs]e|copy|unlicense)", path.name, re.I)]
    if not files:
        sys.exit(f"{name} {version} no trae el texto de su licencia")
    # De un «A o B» se toma MIT si está; los avisos que se suman van siempre.
    mit = [path for path in files if re.search(r"mit$|mit\.", path.name, re.I)]
    also = [path for path in files if re.search(r"unicode|copyright", path.name, re.I)]
    out.append(f"== {name} {version} | {package['license']}")
    for path in (mit or files) + [path for path in also if path not in (mit or files)]:
        text = path.read_text(encoding="utf-8").strip()
        if text in texts:
            out.append(f"[El mismo texto que / same text as {texts[text]}]")
        else:
            texts[text] = f"{name} {version}"
            out.append(text)
    out.append("")
pathlib.Path(sys.argv[1]).write_text("\n".join(out) + "\n", encoding="utf-8", newline="\r\n")
print(f"{sum(line.startswith('== ') for line in out)} componentes")
