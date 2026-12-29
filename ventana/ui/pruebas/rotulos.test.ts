import { test } from "node:test";
import assert from "node:assert/strict";
import { mapaDeAntes, columnaDeDiferencia, partesDeDiferencia } from "../src/rotulos.ts";
import { es } from "../src/textos/es.ts";

// Punto 13.
test("en un teclado nunca guardado la diferencia es con lo que se abrió", () => {
  assert.equal(columnaDeDiferencia(null, es), "vs. al abrir");
  assert.equal(columnaDeDiferencia("/x/mio.json", es), "vs. guardado");
});

// Punto 11.
test("el mapa de carga se atenúa mientras sus cifras son de antes", () => {
  assert.equal(mapaDeAntes("carga", false), true);
  assert.equal(mapaDeAntes("carga", true), false);
  assert.equal(mapaDeAntes("dedo", false), false);
});

// Punto 14: la frase larga se parte para caber en la columna.
test("«menos de» va en su línea, con el mismo texto", () => {
  assert.deepEqual(partesDeDiferencia("menos de −0,01 pp"), ["menos de ", "−0,01 pp"]);
  assert.deepEqual(partesDeDiferencia("+0,82 pp"), [null, "+0,82 pp"]);
});
