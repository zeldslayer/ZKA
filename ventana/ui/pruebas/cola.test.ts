import { test } from "node:test";
import assert from "node:assert/strict";
import { creaApi, type Invoca } from "../src/api.ts";

/** Un `invoke` que no contesta hasta que se le diga; apunta lo que ha salido. */
function retenido() {
  const salidas: string[] = [];
  const pendientes: { bien: () => void; mal: () => void }[] = [];
  const invoke: Invoca = <T>(orden: string) => {
    salidas.push(orden);
    return new Promise<T>((bien, mal) => pendientes.push({ bien: () => bien(undefined as T), mal: () => mal(new Error(orden)) }));
  };
  const vuelta = () => new Promise((listo) => setImmediate(listo));
  return { salidas, pendientes, invoke, vuelta };
}

test("una orden no sale hasta que la anterior ha contestado", async () => {
  const { salidas, pendientes, invoke, vuelta } = retenido();
  const api = creaApi(invoke);
  void api.edit({ clear: { key: "C01", layer: null, level: "plain" } });
  void api.save(false);
  void api.undo();
  await vuelta();
  assert.deepEqual(salidas, ["edit"]);
  pendientes[0]!.bien();
  await vuelta();
  assert.deepEqual(salidas, ["edit", "save"]);
  pendientes[1]!.bien();
  await vuelta();
  assert.deepEqual(salidas, ["edit", "save", "undo"]);
});

test("una orden rechazada no detiene las siguientes, y su rechazo llega a quien la dio", async () => {
  const { salidas, pendientes, invoke, vuelta } = retenido();
  const api = creaApi(invoke);
  const primera = api.undo();
  void api.redo();
  await vuelta();
  pendientes[0]!.mal();
  await assert.rejects(primera);
  await vuelta();
  assert.deepEqual(salidas, ["undo", "redo"]);
});

test("la contestación al cierre no espera a la cola", async () => {
  const { salidas, invoke, vuelta } = retenido();
  const api = creaApi(invoke);
  void api.openFile();
  void api.closeAck(1);
  await vuelta();
  assert.deepEqual(salidas.sort(), ["close_ack", "open_file"]);
});
