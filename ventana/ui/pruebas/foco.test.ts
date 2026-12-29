import { test } from "node:test";
import assert from "node:assert/strict";
import { focoDePestanas } from "../src/foco.ts";

/** Elementos de mentira: quién tiene el foco y qué hay dentro de cada panel. */
function monta() {
  let activo = "nada";
  const elemento = (nombre: string) => ({ nombre, focus: () => void (activo = nombre) });
  const [campo, tabla, teclado, estadistica, texto] = ["campo", "tabla", "pestana-teclado", "pestana-estadistica", "texto"].map(elemento);
  const panel = (...dentro: unknown[]) => ({ contains: (x: unknown) => dentro.includes(x) });
  return { foco: focoDePestanas(), activo: () => activo, campo: campo!, tabla: tabla!, teclado: teclado!, estadistica: estadistica!, texto: texto!, panel };
}

test("al cambiar de pestaña el foco deja el campo oculto y pasa a la pestaña", () => {
  const { foco, activo, campo, estadistica, texto, panel } = monta();
  foco.antes(campo, panel(campo), estadistica);
  assert.equal(activo(), "pestana-estadistica");
  // El selector de arriba se sigue viendo: se queda con el foco.
  const otro = monta();
  otro.foco.antes(texto, panel(campo), otro.estadistica);
  assert.equal(otro.activo(), "nada");
});

test("el foco vuelve a la tabla al volver a su pestaña, si era suyo", () => {
  const { foco, activo, tabla, teclado, estadistica, panel } = monta();
  foco.entra(tabla, tabla);
  foco.antes(tabla, panel(tabla), teclado);
  foco.despues("teclado", tabla);
  assert.equal(activo(), "pestana-teclado");
  foco.despues("estadistica", tabla);
  assert.equal(activo(), "tabla");

  const otro = monta();
  otro.foco.entra(otro.tabla, otro.tabla);
  otro.foco.entra(otro.campo, otro.tabla);
  otro.foco.antes(null, null, estadistica);
  otro.foco.despues("estadistica", otro.tabla);
  assert.equal(otro.activo(), "nada");
});
