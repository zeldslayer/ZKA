import { test } from "node:test";
import assert from "node:assert/strict";
import { tramos, type Respuesta } from "../src/tramos.ts";

/** Un Rust que contesta cuando se le dice. */
function monta() {
  const pedidos: { desde: number; hasta: number; contesta: (revision: number) => Promise<void> }[] = [];
  const almacen = tramos({
    tamano: 10,
    pide: (desde, hasta) =>
      new Promise<Respuesta<string>>((listo) =>
        pedidos.push({
          desde,
          hasta,
          contesta: async (revision) => {
            listo({ revision, filas: Array.from({ length: hasta - desde }, (_, i) => `r${revision} f${desde + i}`) });
            await new Promise((r) => setImmediate(r));
          },
        }),
      ),
    llega: () => {},
  });
  return { almacen, pedidos };
}

test("pide el tramo de lo que se ve, una sola vez", async () => {
  const { almacen, pedidos } = monta();
  almacen.de(1, 25);
  almacen.quiere(2, 8);
  almacen.quiere(2, 8);
  assert.deepEqual(pedidos.map((p) => [p.desde, p.hasta]), [[0, 10]]);
  await pedidos[0]!.contesta(1);
  assert.equal(almacen.fila(3), "r1 f3");
  almacen.quiere(2, 8);
  assert.equal(pedidos.length, 1);
});

test("al cambiar de resultado no queda nada del anterior", async () => {
  const { almacen, pedidos } = monta();
  almacen.de(1, 25);
  almacen.quiere(0, 8);
  await pedidos[0]!.contesta(1);
  almacen.de(2, 25);
  assert.equal(almacen.fila(3), null);
  almacen.quiere(0, 8);
  assert.equal(pedidos.length, 2);
});

test("un tramo de otra revisión que llega tarde no se guarda", async () => {
  const { almacen, pedidos } = monta();
  almacen.de(1, 25);
  almacen.quiere(0, 8);
  almacen.de(2, 25);
  almacen.quiere(0, 8);
  await pedidos[0]!.contesta(1);
  assert.equal(almacen.fila(3), null);
  // Y se vuelve a pedir para la de ahora.
  await pedidos[1]!.contesta(2);
  assert.equal(almacen.fila(3), "r2 f3");
});

// Mientras se arrastra la barra no se encola un pedido por cada posición.
test("con un pedido en camino, luego solo se pide lo último que se quiso", async () => {
  const { almacen, pedidos } = monta();
  almacen.de(1, 1000);
  almacen.quiere(0, 8);
  almacen.quiere(300, 308);
  almacen.quiere(700, 708);
  await pedidos[0]!.contesta(1);
  assert.deepEqual(pedidos.map((p) => p.desde), [0, 700]);
});

test("copiar pide las filas que falten y las da todas, o ninguna si cambia el resultado", async () => {
  const { almacen, pedidos } = monta();
  almacen.de(1, 25);
  const copia = almacen.todas([[8, 12]]);
  await pedidos[0]!.contesta(1);
  await pedidos[1]!.contesta(1);
  assert.deepEqual(await copia, ["r1 f8", "r1 f9", "r1 f10", "r1 f11"]);
  const tarde = almacen.todas([[20, 25]]);
  await pedidos[2]!.contesta(2);
  assert.equal(await tarde, null);
});

test("un pedido que falla no deja la tabla sin pedir más", async () => {
  let veces = 0;
  const almacen = tramos<string>({
    tamano: 10,
    pide: async () => {
      if (++veces === 1) throw new Error("cerrando");
      return { revision: 1, filas: ["a"] };
    },
    llega: () => {},
  });
  almacen.de(1, 1);
  almacen.quiere(0, 1);
  await new Promise((r) => setImmediate(r));
  almacen.quiere(0, 1);
  await new Promise((r) => setImmediate(r));
  assert.equal(almacen.fila(0), "a");
});
