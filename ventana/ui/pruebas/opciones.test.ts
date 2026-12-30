import { test } from "node:test";
import assert from "node:assert/strict";
import { cambiadas, deFabrica, valorALaVista, opcionesDe } from "../src/opciones.ts";
import { es } from "../src/textos/es.ts";

const categorias = es.opciones.categorias;
const fabrica = { scope: "text", thumbs: "include", shift: "opposite", caps_lock: false, numpad: false, lsb: 100 } as const;

// U14-A2 §5.
test("las categorías y sus opciones, en su orden", () => {
  assert.deepEqual(
    categorias.map((c) => [c.nombre, c.opciones.map((o) => o.nombre)]),
    [
      ["Qué se cuenta", ["Ámbito", "Pulgares"]],
      ["Cómo se teclea", ["Shift preferido", "Bloq Mayús", "Teclado numérico"]],
      ["Umbrales", ["LSB desde"]],
    ],
  );
});

test("cada opción se explica y lo de fábrica es uno de sus valores", () => {
  for (const opcion of opcionesDe(categorias)) {
    const frases = opcion.explica.split(/(?<=\.) (?=[A-ZÁÉÍÓÚ])/);
    assert.ok(frases.length === 2 || frases.length === 3, `${opcion.nombre}: ${frases.length}`);
    assert.ok(opcion.valores.some(([valor]) => valor === opcion.fabrica), opcion.nombre);
  }
  assert.deepEqual(deFabrica(categorias), fabrica);
});

test("cuenta las que no están como de fábrica", () => {
  assert.deepEqual(cambiadas(fabrica, categorias, false), []);
  assert.deepEqual(cambiadas({ ...fabrica, lsb: 125, scope: "alphabetic" }, categorias, false), ["scope", "lsb"]);
  assert.equal(es.texto.opcionesCambiadas(0), "Opciones");
  assert.equal(es.texto.opcionesCambiadas(1), "Opciones (1)");
});

test("sin teclas numéricas, el numérico no cuenta y se ve como de fábrica", () => {
  const pedido = { ...fabrica, numpad: true };
  const numerico = opcionesDe(categorias).find((o) => o.id === "numpad")!;
  assert.deepEqual(cambiadas(pedido, categorias, false), []);
  assert.equal(valorALaVista(pedido, numerico, false), false);
  assert.deepEqual(cambiadas(pedido, categorias, true), ["numpad"]);
  assert.equal(valorALaVista(pedido, numerico, true), true);
});
