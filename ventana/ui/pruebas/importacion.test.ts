import { test } from "node:test";
import assert from "node:assert/strict";
import { entendido, falta, inicial, nombrado, peticion } from "../src/importacion.ts";

const fuentes = { id: 1, archivos: 2, nombre: "a.txt, b.txt", carpeta: false };
const lleno = { ...inicial(true), fuentes, nombre: " mio ", unidad: "line" as const };

test("al empezar no hay nada elegido sobre qué es un documento, y sin ello no se importa", () => {
  assert.equal(inicial(true).unidad, null);
  assert.deepEqual(falta({ ...lleno, unidad: null }), ["unidad"]);
  assert.equal(peticion({ ...lleno, unidad: null }, false), null);
});

test("la petición de un corpus nuevo lleva lo de la consola si no se toca «Avanzado»", () => {
  assert.deepEqual(peticion(lleno, false), {
    destination: "open",
    project: null,
    sources: 1,
    migrate: false,
    unit: "line",
    into: {
      new: { name: "mio", families: ["n1", "n2", "n3", "s1"], remove: [], boundary: [], partitions: null, fingerprints: true },
    },
    encoding: "auto",
    replace_invalid: false,
  });
});

test("sin proyecto abierto se ofrece uno nuevo, y hay que elegir su archivo", () => {
  assert.equal(inicial(false).destino, "new");
  assert.deepEqual(falta(inicial(false)), ["proyecto", "archivos", "nombre", "unidad"]);
});

test("«Avanzado»: grafemas sueltos, particiones y familias", () => {
  const cambiado = { ...lleno, quitar: "é x", cortar: "👩‍👩‍👧", particiones: "8", familias: ["n2"], huellas: false };
  const nuevo = (peticion(cambiado, true)!.into as { new: Record<string, unknown> }).new;
  assert.deepEqual(nuevo.remove, ["é", " ", "x"]);
  assert.deepEqual(nuevo.boundary, ["👩‍👩‍👧"]);
  assert.equal(nuevo.partitions, 8);
  assert.deepEqual(nuevo.families, ["n2"]);
  assert.deepEqual(falta({ ...lleno, familias: [], particiones: "0" }), ["familias", "particiones"]);
});

test("añadir a un corpus pide cuál y no manda nombre ni familias; uno nuevo no tiene a cuál", () => {
  const anadir = { ...lleno, corpus: "add" as const, anadirA: null };
  assert.deepEqual(falta(anadir), ["corpus"]);
  const diario = { kind: "corpus" as const, name: "diario", version: 2, label: "diario@2" };
  assert.deepEqual(peticion({ ...anadir, anadirA: diario }, false)!.into, { add: { name: "diario", version: 2 } });
  // En un proyecto que no es el abierto, siempre es un corpus nuevo.
  assert.ok("new" in peticion({ ...anadir, destino: "new", archivoNuevo: { id: 2, nombre: "p.zka" } }, false)!.into);
});

test("se añade con el nombre real, no con el que se enseña", () => {
  const notas = { kind: "corpus" as const, name: "Notas \u2328\ufe0f", version: 1, label: "Notas \u2328[U+FE0F]@1" };
  const anadir = { ...lleno, corpus: "add" as const, anadirA: notas };
  assert.deepEqual(peticion(anadir, false)!.into, { add: { name: "Notas \u2328\ufe0f", version: 1 } });
});

test("quitar y cortar admiten caracteres y «U+» con su código", () => {
  assert.deepEqual(entendido("U+000A, u+00a0").grafemas, ["\n", ",", " ", "\u00a0"]);
  assert.deepEqual(entendido("aU+1F600U+000DU+000A").grafemas, ["a", "\u{1F600}", "\r", "\n"]);
  assert.deepEqual(entendido("U +").grafemas, ["U", " ", "+"]);
  const nuevo = (peticion({ ...lleno, quitar: "U+000A", cortar: "U+0009;" }, false)!.into as { new: Record<string, unknown> }).new;
  assert.deepEqual(nuevo.remove, ["\n"]);
  assert.deepEqual(nuevo.boundary, ["\t", ";"]);
});

test("un «U+» que no vale se dice y no deja importar", () => {
  for (const mal of ["U+", "U+12", "U+00G0", "U+D800", "U+110000"]) {
    assert.equal(entendido(`x${mal}`).mal?.startsWith("U+"), true, mal);
    assert.deepEqual(falta({ ...lleno, quitar: mal }), ["quitar"], mal);
    assert.equal(peticion({ ...lleno, cortar: mal }, false), null, mal);
  }
});

test("lo entendido se enseña con nombres que se ven", () => {
  const vistos = ["\n", ",", " ", "é", "\u0301", "\u200d", "\u2328\ufe0f"].map((g) => nombrado(g, "coma"));
  assert.deepEqual(vistos, ["U+000A", "coma", "␠", "é", "U+0301", "U+200D", "\u2328\ufe0f"]);
});

test("en otro proyecto que ya existe se puede añadir a uno de sus corpus", () => {
  const diario = { kind: "corpus" as const, name: "diario", version: 2, label: "diario@2" };
  const otro = { ...lleno, destino: "existing" as const, archivoExistente: { id: 3, nombre: "v2.zka" }, corpus: "add" as const, anadirA: null };
  const con = { ...otro, corporaExistente: [diario] };
  assert.deepEqual(falta(con), ["corpus"]);
  assert.deepEqual(peticion({ ...con, anadirA: diario }, false)!.into, { add: { name: "diario", version: 2 } });
});

test("«U+» con más de seis cifras no vale", () => {
  for (const escrito of ["U+0000041", "x U+10FFFF0, y"]) {
    assert.equal(entendido(escrito).mal, escrito.match(/U\+[0-9A-F]+/)![0], escrito);
  }
});

test("lo entendido no repite signos", () => {
  assert.deepEqual(entendido("U+000A, U+0020").grafemas, ["\n", ",", " "]);
  assert.deepEqual(entendido("aaU+0061 ").grafemas, ["a", " "]);
});
