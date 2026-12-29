import assert from "node:assert/strict";
import { test } from "node:test";
import { nombresDe, trozos } from "../src/patron.ts";
import { es } from "../src/textos/es.ts";

test("el espacio y Enter llevan signo; las letras quedan igual", () => {
  assert.deepEqual(trozos("a␠[U+000A]"), [
    { texto: "a" },
    { signo: "espacio", codigo: "U+0020" },
    { signo: "enter", codigo: "U+000A" },
  ]);
  assert.deepEqual(trozos("a … b"), [{ texto: "a … b" }]);
});

test("lo invisible sin signo enseña su código, y un ␠ de verdad no es un espacio", () => {
  assert.deepEqual(trozos("[U+200B]"), [{ signo: null, codigo: "U+200B" }]);
  assert.deepEqual(trozos("[U+2420]"), [{ signo: null, codigo: "U+2420" }]);
});

test("corchetes sueltos son texto", () => {
  assert.deepEqual(trozos("[U+"), [{ texto: "[U+" }]);
});

test("los nombres, en su orden y repetidos si se repiten", () => {
  const n = es.invisibles;
  assert.deepEqual(nombresDe("␠[U+000A]", n), ["espacio", "Enter, salto de línea"]);
  assert.deepEqual(nombresDe("␠␠", n), ["espacio", "espacio"]);
  assert.deepEqual(nombresDe("abc", n), []);
});
