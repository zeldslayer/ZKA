import { test } from "node:test";
import assert from "node:assert/strict";
import { cambiado, conElObjetivoDe, conObjetivo, editable, focoTras, guardaSinPisar, iguales, pon, pareja, sinObjetivo, igualadas } from "../src/perfil.ts";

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

function guardando(respuestas: ({ kind: string; message: string } | null)[], contesta: string | null = null) {
  const hecho: string[] = [];
  const preguntado: string[][] = [];
  const va = guardaSinPisar({
    guarda: async (pisando) => {
      hecho.push(pisando ? "pisa" : "guarda");
      const problema = respuestas.shift();
      if (problema) throw problema;
    },
    pregunta: async (mensaje) => {
      preguntado.push([mensaje]);
      return contesta;
    },
    recarga: async () => void hecho.push("recarga"),
  });
  return { va, hecho, preguntado };
}

const cambiadoPorFuera = { kind: "changed", message: "ha cambiado" };

test("si el archivo no cambió, se guarda sin preguntar", async () => {
  const { va, hecho, preguntado } = guardando([null]);
  assert.equal(await va, true);
  assert.deepEqual(hecho, ["guarda"]);
  assert.deepEqual(preguntado, []);
});

test("si cambió por fuera, se pregunta: pisar, volver a cargar o cancelar", async () => {
  const pisa = guardando([cambiadoPorFuera, null], "pisar");
  assert.equal(await pisa.va, true);
  assert.deepEqual(pisa.hecho, ["guarda", "pisa"]);
  assert.deepEqual(pisa.preguntado, [["ha cambiado"]]);

  const carga = guardando([cambiadoPorFuera], "recargar");
  assert.equal(await carga.va, false);
  assert.deepEqual(carga.hecho, ["guarda", "recarga"]);

  for (const respuesta of ["cancelar", null]) {
    const deja = guardando([cambiadoPorFuera], respuesta);
    assert.equal(await deja.va, false);
    assert.deepEqual(deja.hecho, ["guarda"]);
  }
});

test("otro problema al guardar no se traga", async () => {
  const { va } = guardando([{ kind: "refused", message: "no se pudo escribir" }]);
  await assert.rejects(va, { message: "no se pudo escribir" });
});

test("restaurar deja la carga objetivo que hay a la vista, también sin guardar", () => {
  const restaurado = conObjetivo(borrador);
  const visto = pon(conObjetivo(borrador), "target.LP", "4", false);
  const queda = conElObjetivoDe(restaurado, pon(visto, "up", "3", false));
  assert.equal(queda.values["target.LP"], "4");
  assert.equal(queda.values.up, "1");
  assert.deepEqual(conElObjetivoDe(restaurado, borrador), borrador);
});

test("tras cada orden el foco va a un sitio que sigue ahí", () => {
  assert.equal(focoTras("copiar"), "titulo");
  assert.equal(focoTras("renombrar"), "titulo");
  // «Usar» y «Guardar» se apagan al hacer lo suyo.
  assert.equal(focoTras("usar"), "cerrar");
  assert.equal(focoTras("guardar"), "cerrar");
  assert.equal(focoTras("borrar"), "indice");
});

test("con el cuadro del nombre abierto, los pesos no se editan", () => {
  assert.equal(editable(false, false), true);
  assert.equal(editable(false, true), false);
  assert.equal(editable(true, false), false);
});
