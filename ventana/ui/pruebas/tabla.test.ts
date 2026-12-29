import { test } from "node:test";
import assert from "node:assert/strict";
import { ariaDe, ordena, pedidoInicial } from "../src/tabla.ts";

const ordenada = { sorted: "share" as const, ascending: false };

test("pulsar la columna por la que está ordenada cambia el sentido; otra empieza de mayor a menor", () => {
  assert.deepEqual(ordena(pedidoInicial, ordenada, "share"), { ...pedidoInicial, column: "share", ascending: true });
  assert.deepEqual(ordena(pedidoInicial, ordenada, "count"), { ...pedidoInicial, column: "count", ascending: false });
});

test("por patrón siempre es de menor a mayor", () => {
  assert.deepEqual(ordena(pedidoInicial, ordenada, "pattern"), { ...pedidoInicial, column: "pattern", ascending: true });
  assert.equal(ariaDe({ sorted: "pattern", ascending: false }, "pattern"), "ascending");
});

test("la cabecera dice el orden, que es el de la tabla y no el pedido", () => {
  assert.equal(ariaDe(ordenada, "share"), "descending");
  assert.equal(ariaDe(ordenada, "count"), "none");
});
