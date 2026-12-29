import { test } from "node:test";
import assert from "node:assert/strict";
import { mapaDeAntes, columnaDeDiferencia } from "../src/rotulos.ts";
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
