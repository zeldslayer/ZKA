import assert from "node:assert/strict";
import { test } from "node:test";
import { coloca } from "../src/colocar.ts";

const ventana = { ancho: 1280, alto: 720 };

test("cabe: empieza donde el botón", () => {
  assert.deepEqual(coloca({ left: 100, right: 180, bottom: 60 }, 272, ventana), { left: 100, top: 64, maxHeight: 648 });
});

test("en la columna de métricas se corre a la izquierda, sin salirse", () => {
  // 1052 + 272 pasa de 1280: acaba donde el botón, 1140 − 272.
  assert.equal(coloca({ left: 1052, right: 1140, bottom: 60 }, 272, ventana).left, 868);
  assert.equal(coloca({ left: 1190, right: 1279, bottom: 60 }, 272, ventana).left, 1000);
});

test("en una ventana estrecha no se sale por la izquierda", () => {
  assert.equal(coloca({ left: 60, right: 140, bottom: 60 }, 272, { ancho: 300, alto: 400 }).left, 8);
});
