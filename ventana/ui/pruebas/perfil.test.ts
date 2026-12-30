import { test } from "node:test";
import assert from "node:assert/strict";
import { cambiado, conObjetivo, iguales, pon, pareja, sinObjetivo, igualadas } from "../src/perfil.ts";

const valores = { LP: "1,6", LR: "1,3", LM: "1,1", LI: "1", LT: "1", RT: "1", RI: "1", RM: "1,1", RR: "1,3", RP: "1,6", up: "1" };
const borrador = { formula: "straight", values: valores };

test("cada dedo tiene su pareja en la otra mano", () => {
  assert.equal(pareja("LP"), "RP");
  assert.equal(pareja("RI"), "LI");
  assert.equal(pareja("target.LT"), "target.RT");
  assert.equal(pareja("up"), null);
});

test("con las dos manos iguales, al cambiar un dedo cambia su pareja", () => {
  assert.equal(iguales(valores), true);
  assert.equal(pon(borrador, "LP", "2", true).values.RP, "2");
  assert.equal(pon(borrador, "LP", "2", false).values.RP, "1,6");
  assert.equal(pon(borrador, "up", "2", true).values.up, "2");
});

test("se ve que no coinciden, y al marcar la casilla la derecha toma la izquierda", () => {
  const distinto = pon(borrador, "RM", "3", false);
  assert.equal(iguales(distinto.values), false);
  assert.equal(igualadas(distinto).values.RM, "1,1");
});

test("hay cambios sin guardar si algo no es como está guardado", () => {
  assert.equal(cambiado(borrador, { formula: "straight", values: { ...valores } }), false);
  assert.equal(cambiado(borrador, pon(borrador, "up", "2", false)), true);
  assert.equal(cambiado(borrador, { ...borrador, formula: "log" }), true);
  assert.equal(cambiado(borrador, conObjetivo(borrador)), true);
});

test("la carga objetivo se pone con diez casillas iguales, que suman 100, y se quita", () => {
  const con = conObjetivo(borrador);
  assert.equal(con.values["target.LP"], "10");
  assert.equal(Object.keys(con.values).filter((k) => k.startsWith("target.")).length, 10);
  assert.deepEqual(sinObjetivo(con), borrador);
});
