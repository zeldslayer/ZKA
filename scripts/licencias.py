"""Reúne las licencias de lo que va dentro de zka.exe: licencias.py DESTINO.txt DESTINO-RUST.html [CARGO.toml UI]

Con los dos últimos, además lo de la ventana: su Cargo.toml y la carpeta con sus paquetes de npm.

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
# Solo en la ventana. OFL-1.1 es la de Noto Sans (Q163). MPL-2.0 (Q110) obliga a decir dónde está el código, sin cambiar.
WINDOW = {"MPL-2.0", "0BSD", "BSD-3-Clause", "BSD-2-Clause", "ISC", "Apache-2.0 WITH LLVM-exception", "OFL-1.1"}
manifest, ui = (sys.argv[3], pathlib.Path(sys.argv[4])) if len(sys.argv) > 3 else (None, None)
if manifest:
    REVIEWED |= WINDOW


def cargo(*arguments):
    where = ["--manifest-path", manifest] if manifest else []
    return subprocess.run(["cargo", *arguments, *where], check=True, capture_output=True, encoding="utf-8").stdout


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
# Las tablas de las distribuciones van dentro, sacadas de estos datos (U13-C).
letters = pathlib.Path(__file__).resolve().parent.parent / "src/keyboard/letters"
for what, file in (
    ("Unicode CLDR 43.1, keyboards/windows", "LICENSE-cldr.txt"),
    ("xkeyboard-config, symbols", "LICENSE-xkeyboard-config.txt"),
):
    out += [f"== {what}", (letters / file).read_text(encoding="utf-8-sig").strip(), ""]
texts = {}
bare = []
for package in sorted(packages, key=lambda package: (package["name"], package["version"])):
    name, version = package["name"], package["version"]
    if (name, "v" + version) not in wanted or package["source"] is None:
        continue
    names = set(re.split(r"\s+OR\s+|\s+AND\s+|/|[()]", package["license"])) - {""}
    if unknown := {license.strip() for license in names} - REVIEWED:
        sys.exit(f"licencia sin revisar en {name} {version}: {unknown}")
    folder = pathlib.Path(package["manifest_path"]).parent
    files = [path for path in sorted(folder.iterdir()) if re.match(r"(licen[cs]e|copy|unlicense)", path.name, re.I)]
    if not files and not manifest:
        sys.exit(f"{name} {version} no trae el texto de su licencia")
    if not files:
        # Pasa con unos pocos de Tauri: se dice quién y dónde; el texto está con otro paquete.
        bare.append(f"{name} {version} ({package['license']})")
        by = ", ".join(package["authors"]) or "sus autores / its authors"
        out += [f"== {name} {version} | {package['license']}", f"Copyright (c) {by}", f"https://crates.io/crates/{name}/{version}", ""]
        continue
    # De un «A o B» se toma MIT si está; los avisos que se suman van siempre.
    mit = [path for path in files if re.search(r"mit$|mit\.", path.name, re.I)]
    also = [path for path in files if re.search(r"unicode|copyright", path.name, re.I)]
    out.append(f"== {name} {version} | {package['license']}")
    if "MPL-2.0" in names:
        out.append(f"Código fuente, sin cambios / unmodified source: https://crates.io/crates/{name}/{version}")
    for path in (mit or files) + [path for path in also if path not in (mit or files)]:
        text = path.read_text(encoding="utf-8").strip()
        if text in texts:
            out.append(f"[El mismo texto que / same text as {texts[text]}]")
        else:
            texts[text] = f"{name} {version}"
            out.append(text)
    out.append("")
if ui:
    lock = json.loads((ui / "package-lock.json").read_text(encoding="utf-8"))
    for where, package in sorted(lock["packages"].items()):
        if not where or package.get("dev"):
            continue
        name, version, license = where.split("node_modules/")[-1], package["version"], package["license"]
        if unknown := set(re.split(r"\s+OR\s+|\s+AND\s+|[()]", license)) - {""} - REVIEWED:
            sys.exit(f"licencia sin revisar en {name} {version}: {unknown}")
        files = [path for path in sorted((ui / where).iterdir()) if re.match(r"licen[cs]e", path.name, re.I)]
        if not files:
            sys.exit(f"{name} {version} no trae el texto de su licencia")
        out.append(f"== {name} {version} | {license}")
        out += [path.read_text(encoding="utf-8").strip() for path in files] + [""]
pathlib.Path(sys.argv[1]).write_text("\n".join(out) + "\n", encoding="utf-8", newline="\r\n")
if bare:
    print("Sin texto propio:", "; ".join(bare))
print(f"{sum(line.startswith('== ') for line in out)} componentes")
