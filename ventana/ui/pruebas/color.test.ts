import { test } from "node:test";
import assert from "node:assert/strict";
import { along, contrast, letterOn } from "../src/color.ts";

// Valores conocidos de WCAG 2: negro sobre blanco 21, y #767676 es el gris
// más claro que llega a 4,5 sobre blanco (4,54).
test("el contraste es el de WCAG", () => {
  assert.equal(contrast("#000000", "#ffffff"), 21);
  assert.equal(contrast("#ffffff", "#ffffff"), 1);
  assert.equal(contrast("#767676", "#ffffff").toFixed(2), "4.54");
});

test("sobre un color, la letra es la negra o la blanca que más contraste", () => {
  assert.equal(letterOn("#f2f7fd"), "#000000");
  assert.equal(letterOn("#0555b7"), "#ffffff");
});

// Calculado a mano: a mitad del primer paso de ocho (1/16), cada canal es la
// media de #f2f7fd y #d9ebfe: 229,5 → e6; 241 → f1; 253,5 → fe.
test("la escala se interpola entre sus pasos", () => {
  const steps = ["#f2f7fd", "#d9ebfe", "#000000", "#000000", "#000000", "#000000", "#000000", "#000000", "#0555b7"];
  assert.equal(along(steps, 0), "#f2f7fd");
  assert.equal(along(steps, 1), "#0555b7");
  assert.equal(along(steps, 1 / 16), "#e6f1fe");
  assert.equal(along(steps, 1 / 8), "#d9ebfe");
});
