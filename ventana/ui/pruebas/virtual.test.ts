import { test } from "node:test";
import assert from "node:assert/strict";
import { alturaDe, aLaVista, filaTras, primeraEntera, scrollDe, tramoVisible } from "../src/virtual.ts";

// Diez filas de 20 px en una vista de 60: nada que comprimir.
const poca = { total: 10, fila: 20, vista: 60, maximo: 1_000_000 };

test("con pocas filas, la altura y la posición son las de las filas", () => {
  assert.equal(alturaDe(poca), 200);
  // Con 50 px bajados se ve la fila 2 cortada por la mitad, en su sitio (40 px).
  assert.deepEqual(tramoVisible(poca, 50), { desde: 2, hasta: 6, arriba: 40 });
});

// Mil filas de 20 px (20.000) en un elemento de 2.000: cada px de barra son
// 19.900/1.900 px de filas.
const mucha = { total: 1000, fila: 20, vista: 100, maximo: 2000 };

test("pasado el alto máximo, el final de la barra es la última fila", () => {
  assert.equal(alturaDe(mucha), 2000);
  assert.deepEqual(tramoVisible(mucha, 1900), { desde: 995, hasta: 1000, arriba: 1900 });
});

test("a media barra, media tabla", () => {
  // 950 × 19.900 / 1.900 = 9.950: la fila 497, con 10 px ya pasados.
  assert.deepEqual(tramoVisible(mucha, 950), { desde: 497, hasta: 503, arriba: 940 });
});

test("llevar una fila arriba, sin pasarse del final", () => {
  assert.equal(scrollDe(poca, 2), 40);
  assert.equal(scrollDe(mucha, 995), 1900);
  assert.equal(scrollDe(mucha, 999), 1900);
});

test("Inicio, Fin, RePág, AvPág y las flechas mueven la fila, dentro de la tabla", () => {
  // Caben 5 filas enteras.
  assert.equal(filaTras("Home", 500, mucha), 0);
  assert.equal(filaTras("End", 500, mucha), 999);
  assert.equal(filaTras("PageDown", 500, mucha), 505);
  assert.equal(filaTras("PageUp", 3, mucha), 0);
  assert.equal(filaTras("ArrowDown", 999, mucha), 999);
  assert.equal(filaTras("ArrowUp", 7, mucha), 6);
  assert.equal(filaTras("a", 7, mucha), null);
});

test("la fila elegida se trae a la vista solo si está fuera", () => {
  // En la posición 400 de `poca` alargada se ven las filas 20, 21 y 22.
  const lista = { total: 100, fila: 20, vista: 60, maximo: 1_000_000 };
  assert.equal(aLaVista(lista, 21, 400), 400);
  assert.equal(aLaVista(lista, 10, 400), 200);
  // Por abajo queda la última: 30×20 − 60 + 20.
  assert.equal(aLaVista(lista, 30, 400), 560);
});

test("sin nada elegido, la flecha parte de la primera fila a la vista, también a escala", () => {
  // 9.950 px de filas pasados: la 497 está cortada y la primera entera es la 498.
  assert.equal(primeraEntera(mucha, 950), 498);
  assert.equal(primeraEntera(poca, 40), 2);
  assert.equal(primeraEntera(mucha, 1900), 995);
});
