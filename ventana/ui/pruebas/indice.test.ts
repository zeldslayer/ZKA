import { test } from "node:test";
import assert from "node:assert/strict";
import { parteALaVista, partesDe } from "../src/indice.ts";
import { es } from "../src/textos/es.ts";

/** Cuatro partes que empiezan a 0, 300, 700 y 900, y se puede bajar hasta 750. */
const inicios = [0, 300, 700, 900];

test("se está en la última parte que ya ha empezado", () => {
  assert.equal(parteALaVista(inicios, 0, 750, null), 0);
  assert.equal(parteALaVista(inicios, 290, 750, null), 0);
  // A un paso de su título ya se está en ella.
  assert.equal(parteALaVista(inicios, 295, 750, null), 1);
  assert.equal(parteALaVista(inicios, 699, 750, null), 2);
});

test("abajo del todo se está en la última, aunque su título no llegue arriba", () => {
  assert.equal(parteALaVista(inicios, 750, 750, null), 3);
});

test("la pedida en el índice se marca mientras se está donde ella llevó", () => {
  // La tercera y la cuarta llevan a sitios que no suben más.
  assert.equal(parteALaVista(inicios, 700, 750, 2), 2);
  assert.equal(parteALaVista(inicios, 750, 750, 3), 3);
  assert.equal(parteALaVista([0, 300, 800, 900], 750, 750, 2), 2);
  // Al desplazarse de ahí, manda lo que se ve.
  assert.equal(parteALaVista(inicios, 0, 750, 3), 0);
});

test("sin nada que desplazar manda la pedida y, sin ella, la primera", () => {
  assert.equal(parteALaVista(inicios, 0, 0, null), 0);
  assert.equal(parteALaVista(inicios, 0, 0, 2), 2);
});

const seccion = (id: string, title = id) => ({ id, title, notes: [], rows: [], headed: false, explained: [] });

test("el índice de «Ver todas» sigue a las secciones que hay, con nombres cortos", () => {
  const partes = partesDe([seccion("metrics"), seccion("pairs"), seccion("subject")], es.todas.indice);
  assert.deepEqual(
    partes.map((p) => [p.id, p.nombre]),
    [["metrics", "Métricas"], ["pairs", "Parejas"], ["subject", "Datos del análisis"]],
  );
});

test("lo que no se puede escribir va en la parte de la cobertura", () => {
  const partes = partesDe([seccion("coverage"), seccion("missing"), seccion("warnings")], es.todas.indice);
  assert.deepEqual(
    partes.map((p) => [p.id, p.secciones.map((s) => s.id)]),
    [["coverage", ["coverage", "missing"]], ["warnings", ["warnings"]]],
  );
});

test("una sección que el índice no conoce no se pierde: entra con su título", () => {
  const partes = partesDe([seccion("nueva", "Algo nuevo")], es.todas.indice);
  assert.deepEqual(partes.map((p) => p.nombre), ["Algo nuevo"]);
});

test("las parejas del esfuerzo y los demás perfiles van en la parte del esfuerzo", () => {
  const llegan = ["travel", "effort", "effort_pairs", "effort_profiles", "target"].map((id) => seccion(id));
  assert.deepEqual(
    partesDe(llegan, es.todas.indice).map((p) => [p.nombre, p.secciones.map((s) => s.id)]),
    [
      ["Recorrido", ["travel"]],
      ["Esfuerzo", ["effort", "effort_pairs", "effort_profiles"]],
      ["Carga objetivo", ["target"]],
    ],
  );
});
