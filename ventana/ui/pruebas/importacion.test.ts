import { test } from "node:test";
import assert from "node:assert/strict";
import { falta, inicial, peticion } from "../src/importacion.ts";

const fuentes = { archivos: 2, nombre: "a.txt, b.txt", carpeta: false };
const lleno = { ...inicial(true), fuentes, nombre: " mio ", unidad: "line" as const };

test("al empezar no hay nada elegido sobre qué es un documento, y sin ello no se importa", () => {
  assert.equal(inicial(true).unidad, null);
  assert.deepEqual(falta({ ...lleno, unidad: null }), ["unidad"]);
  assert.equal(peticion({ ...lleno, unidad: null }, false), null);
});

test("la petición de un corpus nuevo lleva lo de la consola si no se toca «Avanzado»", () => {
  assert.deepEqual(peticion(lleno, false), {
    destination: "open",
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
  assert.ok("new" in peticion({ ...anadir, destino: "new", archivoNuevo: "p.zka" }, false)!.into);
});

test("se añade con el nombre real, no con el que se enseña", () => {
  const notas = { kind: "corpus" as const, name: "Notas \u2328\ufe0f", version: 1, label: "Notas \u2328[U+FE0F]@1" };
  const anadir = { ...lleno, corpus: "add" as const, anadirA: notas };
  assert.deepEqual(peticion(anadir, false)!.into, { add: { name: "Notas \u2328\ufe0f", version: 1 } });
});
