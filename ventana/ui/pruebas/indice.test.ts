import { test } from "node:test";
import assert from "node:assert/strict";
import { parteALaVista } from "../src/indice.ts";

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
