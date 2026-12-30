import { test } from "node:test";
import assert from "node:assert/strict";
import { familias, LETRAS } from "../src/letra.ts";

// Las listas del encargo U13-D, punto 7.
test("cada letra, con sus sustitutas", () => {
  assert.deepEqual([...LETRAS], ["noto", "segoe"]);
  assert.equal(familias.noto, '"Noto Sans Variable", "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif');
  assert.equal(familias.segoe, '"Segoe UI Variable Text", "Segoe UI Variable", "Segoe UI", "Noto Sans Variable", system-ui, sans-serif');
});
