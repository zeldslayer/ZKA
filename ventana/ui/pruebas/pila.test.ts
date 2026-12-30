import { test } from "node:test";
import assert from "node:assert/strict";
import { repon, type Caja } from "../src/pila.ts";

function cajas(...abiertas: boolean[]) {
  const orden: string[] = [];
  const pila = abiertas.map((open, i): Caja => ({
    open,
    showModal() {
      this.open = true;
      orden.push(`abre ${i}`);
    },
    close() {
      this.open = false;
      orden.push(`cierra ${i}`);
    },
  }));
  return { pila, orden };
}

test("un diálogo que el programa no cerró vuelve a abrirse", () => {
  const { pila, orden } = cajas(true, false);
  repon(pila);
  assert.deepEqual(orden, ["abre 1"]);
});

test("si se cerró uno de debajo, los de encima vuelven a quedar encima", () => {
  const { pila, orden } = cajas(false, true);
  repon(pila);
  assert.deepEqual(orden, ["cierra 1", "abre 0", "abre 1"]);
});

test("con todos abiertos no se toca nada", () => {
  const { pila, orden } = cajas(true, true);
  repon(pila);
  assert.deepEqual(orden, []);
});
