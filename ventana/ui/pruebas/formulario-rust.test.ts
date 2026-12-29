/**
 * El formulario de importar contra el Rust de verdad: lo que se ve es lo que se
 * importa. Habla con `ventana/editor/examples/serie.rs`, que compila si hace falta.
 */
import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { importador, type Avance, type Importador } from "../src/importacion.ts";

const ventana = fileURLToPath(new URL("../..", import.meta.url));

function serie(carpeta: string) {
  const hecho = execFileSync("cargo", ["build", "-q", "-p", "zka-editor", "--example", "serie", "--message-format=json"], { cwd: ventana, encoding: "utf8" });
  const programa = hecho.split("\n").filter(Boolean).map((l) => JSON.parse(l)).find((m) => m.target?.name === "serie" && m.executable)!.executable as string;
  const hijo = spawn(programa, [join(carpeta, "datos")], { stdio: ["pipe", "pipe", "inherit"] });
  const esperan: ((linea: string) => void)[] = [];
  createInterface({ input: hijo.stdout }).on("line", (linea) => esperan.shift()!(linea));
  const pide = async <T>(orden: unknown): Promise<T> => {
    const contesta = new Promise<string>((bien) => esperan.push(bien));
    hijo.stdin.write(JSON.stringify(orden) + "\n");
    const respuesta = JSON.parse(await contesta);
    if (respuesta.error) throw respuesta.error;
    return respuesta.ok as T;
  };
  return { pide, cierra: () => hijo.stdin.end() };
}

async function escena(hace: (e: Awaited<ReturnType<typeof monta>>) => Promise<void>) {
  const carpeta = mkdtempSync(join(tmpdir(), "zka-formulario-"));
  const e = monta(carpeta);
  try {
    await hace(await e);
  } finally {
    (await e).rust.cierra();
    rmSync(carpeta, { recursive: true, force: true });
  }
}

async function monta(carpeta: string) {
  const rust = serie(carpeta);
  const ruta = (nombre: string) => join(carpeta, nombre);
  const escribe = (nombre: string, contenido: string | Uint8Array) => (writeFileSync(ruta(nombre), contenido), ruta(nombre));
  const elige = (nombre: string) => rust.pide<number>({ keep: [ruta(nombre)] });
  const fuentes = async (nombre: string) => ({ id: await elige(nombre), archivos: 1, nombre, carpeta: false });
  const proyecto = async (nombre: string) => ({ id: await elige(nombre), nombre });
  /** Un proyecto vacío: importar en uno nuevo lo que sea y quitarlo sería otro corpus, así que lo crea Rust. */
  const crea = (nombre: string) => rust.pide({ create: ruta(nombre) });
  const form: Importador = importador({
    empieza: (p) => rust.pide<number>({ import_form: p }),
    convertir: async () => true,
    recuperar: async () => true,
    motivo: (e) => e as { kind: string; message: string },
  });
  /** Espera a que acabe, como hace la ventana preguntando cómo va. */
  const acaba = async () => {
    await rust.pide("wait");
    const avance = await rust.pide<Avance>("progress");
    form.llega(avance);
    return avance;
  };
  const corpus = async (nombre: string) => {
    const textos = await rust.pide<{ label: string }[]>({ corpora: ruta(nombre) });
    return textos.map((t) => t.label);
  };
  return { rust, ruta, escribe, elige, fuentes, proyecto, crea, form, acaba, corpus };
}

const INVALIDO = new Uint8Array([0x61, 0xff]);

test("«Corregir…» importa lo que se pidió en la que falló, aunque después se haya elegido otra cosa", () =>
  escena(async ({ rust, ruta, escribe, fuentes, proyecto, crea, form, acaba }) => {
    await crea("A.zka");
    await crea("B.zka");
    await rust.pide({ project: ruta("A.zka") });
    escribe("malo.txt", INVALIDO);
    escribe("otro.txt", "otro texto");

    form.abre(ruta("A.zka"));
    form.pon({ fuentes: await fuentes("malo.txt"), nombre: "malo", unidad: "file" });
    await form.envia();
    // Mientras tanto se prepara otra y se deja.
    form.abre(ruta("A.zka"));
    form.pon({ destino: "existing", archivoExistente: await proyecto("B.zka"), fuentes: await fuentes("otro.txt") });
    form.cierra();
    assert.equal((await acaba()).state, "failed");

    const antes = readFileSync(ruta("B.zka"));
    escribe("malo.txt", "abc");
    form.corrige(ruta("A.zka"));
    assert.equal(form.estado().form.fuentes?.nombre, "malo.txt");
    await form.envia();
    const fin = await acaba();
    assert.equal(fin.summary?.includes("grafemas: 3"), true, `${fin.summary}`);
    assert.equal(fin.project?.path, ruta("A.zka"));
    assert.deepEqual(readFileSync(ruta("B.zka")), antes);
  }));

test("«Volver a intentar…» tras cancelar recupera los textos de la cancelada", () =>
  escena(async ({ rust, ruta, escribe, fuentes, proyecto, crea, form, acaba }) => {
    await crea("A.zka");
    await crea("B.zka");
    await rust.pide({ project: ruta("A.zka") });
    // Grande, para que dé tiempo a cancelarla.
    escribe("grande.txt", "abcdefg hijklmn ".repeat(500_000));
    escribe("otro.txt", "otro texto");

    form.abre(ruta("A.zka"));
    form.pon({ fuentes: await fuentes("grande.txt"), nombre: "grande", unidad: "file" });
    await form.envia();
    assert.equal(await rust.pide("cancel"), true);
    form.abre(ruta("A.zka"));
    form.pon({ destino: "existing", archivoExistente: await proyecto("B.zka"), fuentes: await fuentes("otro.txt") });
    form.cierra();
    assert.equal((await acaba()).state, "cancelled");

    const antes = readFileSync(ruta("B.zka"));
    escribe("grande.txt", "abc");
    form.corrige(ruta("A.zka"));
    await form.envia();
    const fin = await acaba();
    assert.match(fin.summary!, /grafemas: 3$/);
    assert.equal(fin.project?.path, ruta("A.zka"));
    assert.deepEqual(readFileSync(ruta("B.zka")), antes);
  }));

test("con «Uno nuevo» y una carpeta, «Corregir…» crea el que se pidió con lo de su carpeta", () =>
  escena(async ({ rust, ruta, escribe, fuentes, proyecto, form, acaba }) => {
    mkdirSync(ruta("textos"));
    mkdirSync(ruta("otros"));
    escribe("textos/uno.txt", INVALIDO);
    escribe("otros/dos.txt", "otro texto");

    form.abre(null);
    form.pon({ archivoNuevo: await proyecto("nuevo.zka"), fuentes: await fuentes("textos"), nombre: "t", unidad: "file" });
    await form.envia();
    form.abre(null);
    form.pon({ archivoNuevo: await proyecto("otro.zka"), fuentes: await fuentes("otros") });
    form.cierra();
    assert.equal((await acaba()).state, "failed");

    escribe("textos/uno.txt", "abc");
    form.corrige(null);
    assert.equal(form.estado().form.archivoNuevo?.nombre, "nuevo.zka");
    await form.envia();
    const fin = await acaba();
    assert.match(fin.summary!, /grafemas: 3$/);
    assert.equal(fin.project?.path, ruta("nuevo.zka"));
    assert.equal(existsSync(ruta("otro.zka")), false);
    void rust;
  }));

test("un número que Rust no ha dado se rechaza", () =>
  escena(async ({ ruta, form }) => {
    form.abre(null);
    form.pon({ archivoNuevo: { id: 99, nombre: "x.zka" }, fuentes: { id: 98, archivos: 1, nombre: "a.txt", carpeta: false }, nombre: "t", unidad: "file" });
    await form.envia();
    assert.match(form.estado().error!, /elegirlo otra vez/);
    assert.equal(existsSync(ruta("x.zka")), false);
  }));

test("lo del abierto que falló vuelve a él, aunque después se haya abierto otro proyecto", () =>
  escena(async ({ rust, ruta, escribe, fuentes, crea, form, acaba }) => {
    await crea("A.zka");
    await crea("B.zka");
    await rust.pide({ project: ruta("A.zka") });
    escribe("malo.txt", INVALIDO);
    form.abre(ruta("A.zka"));
    form.pon({ fuentes: await fuentes("malo.txt"), nombre: "malo", unidad: "file" });
    await form.envia();
    assert.equal((await acaba()).state, "failed");

    await rust.pide({ project: ruta("B.zka") });
    const antes = readFileSync(ruta("B.zka"));
    escribe("malo.txt", "abc");
    form.corrige(ruta("B.zka"));
    // El diálogo dice a cuál va.
    assert.equal(form.estado().form.destino, "existing");
    assert.equal(form.estado().form.archivoExistente?.nombre, "A.zka");
    await form.envia();
    const fin = await acaba();
    assert.equal(fin.state, "done", `${fin.message}`);
    assert.deepEqual(readFileSync(ruta("B.zka")), antes);
  }));

test("lo que se cambia mientras Rust aún contesta no es lo que se pidió", () =>
  escena(async ({ rust, ruta, escribe, fuentes, crea, form, acaba }) => {
    await crea("A.zka");
    await rust.pide({ project: ruta("A.zka") });
    escribe("malo.txt", INVALIDO);
    form.abre(ruta("A.zka"));
    form.pon({ fuentes: await fuentes("malo.txt"), nombre: "primero", unidad: "file" });
    const enviando = form.envia();
    form.pon({ nombre: "segundo" });
    await enviando;
    await acaba();
    form.corrige(ruta("A.zka"));
    assert.equal(form.estado().form.nombre, "primero");
  }));

test("un proyecto que no vale en «Otro que ya existe» se dice en el diálogo y no queda elegido", () =>
  escena(async ({ rust, escribe, proyecto, form }) => {
    escribe("roto.zka", "no soy un proyecto");
    form.abre(null);
    form.pon({ destino: "existing" });
    const elegido = await proyecto("roto.zka");
    await form.eligeExistente(elegido, () => rust.pide({ corpora_of: elegido.id }));
    assert.equal(form.estado().form.archivoExistente, null);
    assert.match(form.estado().error!, /no es un proyecto de ZKA/);
  }));
