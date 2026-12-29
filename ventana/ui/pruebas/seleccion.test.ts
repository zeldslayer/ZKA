import { test } from "node:test";
import assert from "node:assert/strict";
import { ninguna, pulsa } from "../src/seleccion.ts";

test("pulsar elige una; con Mayús, hasta ella desde la anterior", () => {
  const una = pulsa(ninguna, 5, {});
  assert.deepEqual(una.rangos, [[5, 6]]);
  assert.deepEqual(pulsa(una, 8, { mayus: true }).rangos, [[5, 9]]);
  // Hacia atrás, desde la misma ancla.
  assert.deepEqual(pulsa(pulsa(una, 8, { mayus: true }), 2, { mayus: true }).rangos, [[2, 6]]);
});

test("con Ctrl se añade o se quita una, y los tramos quedan en orden", () => {
  const dos = pulsa(pulsa(ninguna, 9, {}), 3, { control: true });
  assert.deepEqual(dos.rangos, [[3, 4], [9, 10]]);
  const tres = pulsa(pulsa(pulsa(ninguna, 1, {}), 3, { mayus: true }), 2, { control: true });
  assert.deepEqual(tres.rangos, [[1, 2], [3, 4]]);
});
