import { test } from "node:test";
import assert from "node:assert/strict";
import { mapaDeAntes, columnaDeDiferencia, partesDeDiferencia, bytes, comoTexto } from "../src/rotulos.ts";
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

test("los bytes del avance, con una cifra decimal y coma", () => {
  assert.equal(bytes(0), "0 kB");
  assert.equal(bytes(1500), "1,5 kB");
  assert.equal(bytes(12_345_678), "12,3 MB");
});

test("las filas copiadas, una por línea y con tabuladores", () => {
  const filas = [{ pattern: "de", cells: ["12", "3,40", "1,00"] }, { pattern: "␠a", cells: ["7", "—", "0,50"] }];
  assert.equal(comoTexto(filas), "de\t12\t3,40\t1,00\n␠a\t7\t—\t0,50\n");
});
