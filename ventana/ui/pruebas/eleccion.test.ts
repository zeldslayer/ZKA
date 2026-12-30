import { test } from "node:test";
import assert from "node:assert/strict";
import { eleccion, paso, type Contesta, type Elegido } from "../src/eleccion.ts";

/** Un Rust de mentira que contesta cuando se le dice. */
function lento() {
  const pedidos: { choice: Elegido | null; pick: string | null; search: string; contesta: (changed?: string) => void }[] = [];
  const pide: Contesta<{ choice: Elegido; changed: string | null; search: string }> = (choice, pick, search) =>
    new Promise((listo) => {
      pedidos.push({
        choice,
        pick: pick?.name ?? null,
        search,
        contesta: (changed) => {
          const shape = pick?.name ?? choice?.shape ?? "iso";
          listo({ choice: { shape, size: "60", letters: "spanish" }, changed: changed ?? null, search });
        },
      });
    });
  return { pedidos, pide };
}
type Vista = { choice: Elegido; changed: string | null; found: { kind: "letters"; name: string; refusal: string | null }[] | null };
const turno = () => new Promise((listo) => setTimeout(listo));

test("solo vale el último pedido: lo de antes no se ve ni se calcula", async () => {
  const { pedidos, pide } = lento();
  const lista = eleccion(pide);
  lista.abre();
  await turno();
  pedidos[0]!.contesta();
  await turno();
  lista.busca("a");
  await turno();
  lista.busca("az");
  lista.busca("aze");
  await turno();
  // El primero ya había salido; el de en medio no sale.
  pedidos[1]!.contesta();
  await turno();
  assert.equal(lista.foto().vista!.search, "");
  pedidos[2]!.contesta();
  await turno();
  assert.equal(pedidos.length, 3);
  assert.equal(pedidos[2]!.search, "aze");
  assert.equal(lista.foto().vista!.search, "aze");
});

test("lo que se escribe tras elegir parte de lo elegido", async () => {
  const { pedidos, pide } = lento();
  const lista = eleccion(pide);
  lista.abre();
  await turno();
  pedidos[0]!.contesta();
  await turno();
  lista.elige({ kind: "shape", name: "ansi" });
  lista.busca("t");
  await turno();
  pedidos[1]!.contesta();
  await turno();
  assert.equal(pedidos[2]!.choice!.shape, "ansi");
});

test("lo que dijo que cambiaba sigue a la vista mientras se busca, hasta elegir otra cosa", async () => {
  const { pedidos, pide } = lento();
  const lista = eleccion(pide);
  const contesta = async (changed?: string) => {
    await turno();
    pedidos.at(-1)!.contesta(changed);
    await turno();
  };
  lista.abre();
  await contesta();
  lista.elige({ kind: "shape", name: "iso" });
  await contesta("Se pone otra.");
  lista.busca("x");
  await contesta();
  assert.equal(lista.foto().changed, "Se pone otra.");
  lista.elige({ kind: "shape", name: "ansi" });
  await contesta();
  assert.equal(lista.foto().changed, null);
});

test("las flechas, Inicio y Fin recorren una lista sin salirse", () => {
  assert.equal(paso("ArrowDown", 0, 3), 1);
  assert.equal(paso("ArrowDown", 2, 3), 2);
  assert.equal(paso("ArrowUp", 2, 3), 1);
  assert.equal(paso("ArrowUp", 0, 3), -1);
  assert.equal(paso("Home", 2, 3), 0);
  assert.equal(paso("End", 0, 3), 2);
  assert.equal(paso("a", 0, 3), null);
});

// U13-C, revisión 7.
test("Intro antes de la respuesta la espera y no elige de la lista anterior", async () => {
  const pedidos: { pick: string | null; search: string; contesta: () => void }[] = [];
  const hallados: Record<string, string> = { d: "dvorak", az: "french" };
  const pide: Contesta<Vista> = (choice, pick, search) =>
    new Promise((listo) => {
      const found = search ? [{ kind: "letters" as const, name: hallados[search]!, refusal: null }] : null;
      const letters = pick?.name ?? choice?.letters ?? "spanish";
      pedidos.push({ pick: pick?.name ?? null, search, contesta: () => listo({ choice: { shape: "iso", size: "60", letters }, changed: null, found }) });
    });
  const lista = eleccion(pide);
  const contesta = async () => {
    await turno();
    pedidos.at(-1)!.contesta();
    await turno();
  };
  lista.abre();
  await contesta();
  lista.busca("d");
  await contesta();
  // A la vista está lo de «d»; lo de «az» aún no ha llegado.
  lista.busca("az");
  lista.eligePrimero();
  for (let i = 0; i < 4; i++) await contesta();
  assert.deepEqual(
    pedidos.filter((pedido) => pedido.pick).map((pedido) => pedido.pick),
    ["french"],
  );
  assert.equal(lista.foto().vista!.choice.letters, "french");
  assert.equal(lista.foto().vista!.found![0]!.name, "french");
});

// U13-D, punto 8: «Cambiar de teclado» parte del que está abierto.
test("se puede abrir con algo ya elegido", async () => {
  const { pedidos, pide } = lento();
  const abierto = { shape: "ansi", size: "tkl", letters: "us" };
  const lista = eleccion(pide, undefined, abierto);
  lista.abre();
  await turno();
  assert.deepEqual(pedidos[0]!.choice, abierto);
});
