import { test } from "node:test";
import assert from "node:assert/strict";
import { keyAt, neighbour } from "../src/geometria.ts";

const key = (id: string, x: number, y: number, more = {}) => ({ id, x, y, w: 1, h: 1, angle: 0, extra: null, ...more });

test("el puntero está en la tecla que lo contiene, o en ninguna", () => {
  const keys = [key("a", 0.5, 0.5), key("b", 1.5, 0.5)];
  assert.equal(keyAt(keys, 0.9, 0.5), "a");
  assert.equal(keyAt(keys, 1.1, 0.5), "b");
  assert.equal(keyAt(keys, 3, 0.5), null);
});

// Una tecla de 4 × 1 girada 30° en el sentido del reloj (y hacia abajo): su eje
// largo apunta a (cos 30°, sin 30°) = (0,866; 0,5).
test("una tecla girada se acierta donde está dibujada", () => {
  const keys = [key("g", 0, 0, { w: 4, angle: 30 })];
  assert.equal(keyAt(keys, 1.8 * 0.866, 1.8 * 0.5), "g");
  assert.equal(keyAt(keys, 1.8 * 0.866, -1.8 * 0.5), null);
});

// El Intro de ISO: 1,5 × 1 y, desde su esquina superior izquierda, otro
// rectángulo de 1,25 × 2 que empieza 0,25 a la derecha.
test("el segundo rectángulo también es la tecla", () => {
  const keys = [key("enter", 0.75, 0.5, { w: 1.5, extra: [0.25, 0, 1.25, 2] })];
  assert.equal(keyAt(keys, 1, 1.8), "enter");
  assert.equal(keyAt(keys, 0.1, 1.8), null);
});

// Dos filas de tres, la de abajo desplazada media tecla.
test("las flechas van a la tecla vecina en esa dirección", () => {
  const keys = [key("q", 0.5, 0.5), key("w", 1.5, 0.5), key("e", 2.5, 0.5), key("a", 0.8, 1.5), key("s", 1.8, 1.5)];
  assert.equal(neighbour(keys, "w", "left"), "q");
  assert.equal(neighbour(keys, "w", "right"), "e");
  assert.equal(neighbour(keys, "w", "down"), "s");
  assert.equal(neighbour(keys, "s", "up"), "w");
  assert.equal(neighbour(keys, "q", "left"), "q");
});

test("en un teclado partido, la flecha cruza a la otra mitad", () => {
  const keys = [key("izquierda", 0.5, 0.5), key("derecha", 7, 1.2)];
  assert.equal(neighbour(keys, "izquierda", "right"), "derecha");
});
