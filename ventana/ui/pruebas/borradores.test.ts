import { test } from "node:test";
import assert from "node:assert/strict";
import { borradores, clave, type Debajo, type Sitio } from "../src/borradores.ts";
import type { Edit } from "../src/api.ts";

const c01: Sitio = { tecla: "C01", capa: null, nivel: "plain" };
const texto = (valor: string): Debajo => ({ clase: "text", valor });
const nada: Debajo = { clase: "empty", valor: "" };

/** Los borradores sobre un Rust que apunta lo que le llega y rechaza lo que se le diga. */
function monta(rechaza: (edit: Edit) => string | null = () => null) {
  const enviados: Edit[] = [];
  const lista = borradores({
    envia: async (edit) => {
      const motivo = rechaza(edit);
      if (motivo) throw new Error(motivo);
      enviados.push(edit);
    },
    motivo: (error) => (error as Error).message,
    falta: () => "falta algo",
  });
  return { lista, enviados };
}

// A1: escribir, Esc y salir del campo no aplica nada.
test("Esc deja lo que había: el desenfoque que sigue no envía nada", async () => {
  const { lista, enviados } = monta();
  lista.teclea(c01, texto("a"), "x");
  lista.deja(clave(c01));
  await lista.aplica(clave(c01));
  assert.deepEqual(enviados, []);
  assert.equal(lista.hay(), false);
});

// A3, A4 y A5b: antes de seguir, lo escrito llega a Rust.
test("resolver aplica lo escrito y espera; un campo vaciado es «Vacío»", async () => {
  const { lista, enviados } = monta();
  lista.teclea(c01, texto("a"), "x");
  lista.teclea({ ...c01, tecla: "C02" }, texto("s"), "");
  assert.equal(await lista.resuelve(), null);
  assert.deepEqual(enviados, [
    { set_text: { key: "C01", layer: null, level: "plain", text: "x" } },
    { clear: { key: "C02", layer: null, level: "plain" } },
  ]);
  assert.equal(lista.hay(), false);
});

// Punto 2: lo rechazado detiene, y se sabe dónde y por qué.
test("resolver se detiene en lo rechazado y dice el sitio y el motivo", async () => {
  const { lista, enviados } = monta((edit) => ("set_dead" in edit ? "no es una marca" : null));
  lista.teclea(c01, { clase: "dead", valor: "´" }, "a");
  const rechazado = await lista.resuelve();
  assert.deepEqual(rechazado?.sitio, c01);
  assert.equal(rechazado?.error, "no es una marca");
  assert.equal(lista.de(clave(c01))?.valor, "a");
  assert.deepEqual(enviados, []);
});

// A5: la clase elegida se aplica sola si lo escrito vale para ella.
test("al elegir la clase se aplica lo escrito", async () => {
  const { lista, enviados } = monta();
  assert.equal(await lista.elige(c01, texto("a"), "label"), null);
  assert.deepEqual(enviados, [{ set_label: { key: "C01", layer: null, level: "plain", label: "a" } }]);
});

test("si a la clase elegida le falta algo, no se envía nada y detiene lo que siga", async () => {
  const { lista, enviados } = monta();
  const falta = await lista.elige(c01, nada, "label");
  assert.equal(falta, null);
  assert.equal(lista.completo(clave(c01)), false);
  assert.equal((await lista.resuelve())?.error, "falta algo");
  assert.deepEqual(enviados, []);
});

test("vaciar un campo de rótulo, muerta o nombre de capa también es «Vacío»", async () => {
  for (const clase of ["label", "dead", "function"] as const) {
    const { lista, enviados } = monta();
    lista.teclea(c01, { clase, valor: "n" }, "");
    await lista.resuelve();
    assert.deepEqual(enviados, [{ clear: { key: "C01", layer: null, level: "plain" } }], clase);
  }
});

test("una función predefinida o el nombre de una capa", async () => {
  const { lista, enviados } = monta();
  await lista.funcion(c01, nada, "Caps");
  lista.teclea({ ...c01, tecla: "C02" }, { clase: "function", valor: "" }, " nav ");
  await lista.resuelve();
  assert.deepEqual(enviados, [
    { set_function: { key: "C01", layer: null, level: "plain", function: "caps" } },
    { set_function: { key: "C02", layer: null, level: "plain", function: { layer: "nav" } } },
  ]);
});

test("Intro y el desenfoque que le sigue envían una sola vez", async () => {
  const { lista, enviados } = monta();
  lista.teclea(c01, texto("a"), "x");
  await Promise.all([lista.aplica(clave(c01)), lista.aplica(clave(c01)), lista.resuelve()]);
  assert.equal(enviados.length, 1);
});

test("lo escrito mientras se aplica lo anterior no se pierde", async () => {
  const { lista, enviados } = monta();
  lista.teclea(c01, texto("a"), "x");
  const primero = lista.aplica(clave(c01));
  lista.teclea(c01, texto("a"), "xy");
  await primero;
  // Debajo hay ahora lo que se aplicó.
  lista.comprueba(c01, texto("x"));
  assert.equal(lista.de(clave(c01))?.valor, "xy");
  await lista.resuelve();
  assert.equal(enviados.length, 2);
});

// A6: el borrador era de lo que había debajo.
test("si cambia lo de debajo, el borrador se descarta", async () => {
  const { lista, enviados } = monta(() => null);
  await lista.elige(c01, nada, "dead");
  lista.comprueba(c01, nada);
  assert.equal(lista.hay(), true);
  lista.comprueba(c01, texto("s"));
  await lista.aplica(clave(c01));
  assert.equal(lista.hay(), false);
  assert.deepEqual(enviados, []);
});

test("volver a escribir lo que había no deja borrador, y descartar los quita todos", () => {
  const { lista } = monta();
  lista.teclea(c01, texto("a"), "x");
  lista.teclea(c01, texto("a"), "a");
  assert.equal(lista.hay(), false);
  lista.teclea(c01, texto("a"), "x");
  lista.descarta();
  assert.equal(lista.hay(), false);
});

test("quien pinta se entera de cada cambio", async () => {
  const { lista } = monta();
  let cambios = 0;
  const fotos = new Set([lista.foto()]);
  lista.suscribe(() => cambios++);
  lista.teclea(c01, texto("a"), "x");
  fotos.add(lista.foto());
  await lista.resuelve();
  fotos.add(lista.foto());
  assert.equal(cambios, 2);
  assert.equal(fotos.size, 3);
});

test("volver a la clase de debajo sin haber escrito nada deja lo que había", async () => {
  const { lista, enviados } = monta();
  await lista.elige(c01, texto("a"), "function");
  await lista.elige(c01, texto("a"), "text");
  assert.equal(lista.hay(), false);
  assert.deepEqual(enviados, []);
});
