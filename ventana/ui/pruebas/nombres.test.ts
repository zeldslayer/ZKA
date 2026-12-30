import { test } from "node:test";
import assert from "node:assert/strict";
import { nombreDeTecla } from "../src/nombres.ts";
import { es } from "../src/textos/es.ts";

const tecla = {
  id: "C01",
  label: "a",
  kind: "text" as const,
  implicit: false,
  finger: { name: "Meñique izquierdo (LP)" },
  load: null,
  repeated: null,
  rests: [] as string[],
  shared_thumb: false,
};

// El ejemplo de `docs/ENCARGO-U13A.md`.
test("cada tecla se lee con su id, lo que hace y su dedo", () => {
  assert.equal(nombreDeTecla(tecla, es.teclado), "tecla C01, a, meñique izquierdo");
});

test("lo repetido y lo que se usa también se dicen", () => {
  const repetida = { ...tecla, repeated: { new: true, places: 2, in_use: true } };
  assert.equal(nombreDeTecla(repetida, es.teclado), "tecla C01, a, meñique izquierdo, repetida 2 veces, en uso");
});

// U14-A2: la que se reparte no nombra a uno solo.
test("la tecla de los dos pulgares lo dice", () => {
  const barra = { ...tecla, id: "A03", label: "␠", finger: { name: "Pulgar derecho (RT)" }, shared_thumb: true };
  assert.equal(nombreDeTecla(barra, es.teclado), "tecla A03, espacio, los dos pulgares");
});

// U13-D, punto 4.
test("una tecla de reposo lo dice", () => {
  assert.equal(nombreDeTecla({ ...tecla, rests: ["LP"] }, es.teclado), "tecla C01, a, meñique izquierdo, reposo");
});

test("con solo lo que se ve, la carga de la tecla es la de este nivel, y se dice", () => {
  const cargada = { ...tecla, load: { text: "12,34 %" } };
  assert.equal(nombreDeTecla(cargada, es.teclado), "tecla C01, a, meñique izquierdo, 12,34 % de las pulsaciones");
  assert.equal(nombreDeTecla(cargada, es.teclado, true), "tecla C01, a, meñique izquierdo, 12,34 % de las pulsaciones, en este nivel");
});

test("en la vista de esfuerzo se lee el de la tecla en vez de su carga", () => {
  const con = { ...tecla, load: { text: "2,00 %" }, effort: { text: "1,60" } };
  assert.equal(nombreDeTecla(con, es.teclado, false, "esfuerzo"), "tecla C01, a, meñique izquierdo, esfuerzo 1,60");
  assert.equal(nombreDeTecla({ ...con, effort: null }, es.teclado, false, "esfuerzo"), "tecla C01, a, meñique izquierdo, sin cifra de esfuerzo");
});
