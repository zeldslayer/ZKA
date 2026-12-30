import { test } from "node:test";
import assert from "node:assert/strict";
import { along, contrast, letterOn } from "../src/color.ts";
import { esquema, temas } from "../src/colores.ts";

// Los valores de Q129, copiados de `docs/ENCARGO-U13A.md`.
test("los colores son los elegidos", () => {
  assert.equal(esquema.dedos.nombre, "Pastel");
  assert.equal(esquema.carga.nombre, "Azul");
  const claro = esquema.dedos.claro;
  const oscuro = esquema.dedos.oscuro;
  assert.deepEqual(
    [claro.letra, claro.sinDedo, ...["LP", "LR", "LM", "LI", "RI", "LT"].map((d) => claro.dedos[d as "LP"])],
    ["#16181d", "#f1f2f4", "#f8a49d", "#f1c781", "#c7f0ac", "#79daf7", "#caf1fe", "#bdbdc5"],
  );
  assert.deepEqual(
    [oscuro.letra, oscuro.sinDedo, ...["LP", "LR", "LM", "LI", "RI", "LT"].map((d) => oscuro.dedos[d as "LP"])],
    ["#ffffff", "#2a2d35", "#8a5167", "#655333", "#56753d", "#21527e", "#486e92", "#3d3c43"],
  );
  assert.equal(claro.dedos.RP, claro.dedos.LP);
  assert.equal(oscuro.dedos.RT, oscuro.dedos.LT);
  assert.equal(esquema.carga.claro.join(" "), "#f2f7fd #d9ebfe #bfdefe #a6d0fd #8cc3fc #6ba8eb #4b8dda #2c71c9 #0555b7");
  assert.equal(esquema.carga.oscuro.join(" "), "#22262c #20344b #214166 #234e81 #245b9b #266ab6 #2979d1 #2b87ec #3d98fe");
});

for (const tema of ["claro", "oscuro"] as const) {
  test(`la letra tiene 4,5 o más en cada dedo (${tema})`, () => {
    const { letra, sinDedo, dedos } = esquema.dedos[tema];
    for (const fondo of [sinDedo, ...Object.values(dedos)]) {
      assert.ok(contrast(letra, fondo) >= 4.5, `${fondo}: ${contrast(letra, fondo)}`);
    }
  });

  test(`la letra tiene 4,5 o más en toda la escala de carga (${tema})`, () => {
    for (let i = 0; i <= 1000; i++) {
      const fondo = along(esquema.carga[tema], i / 1000);
      assert.ok(contrast(letterOn(fondo), fondo) >= 4.5, fondo);
    }
  });

  test(`los textos de la ventana tienen 4,5 o más (${tema})`, () => {
    const t = temas[tema];
    const pares = [
      [t.texto, t.fondo], [t.texto, t.superficie], [t.suave, t.fondo], [t.suave, t.superficie],
      [t.sobreAcento, t.acento], [t.acento, t.superficie], [t.acento, t.fondo], [t.aviso, t.avisoFondo],
      [t.error, t.superficie], [t.error, t.fondo], [t.sobreRepetido, t.repetido],
    ] as const;
    for (const [letra, fondo] of pares) {
      assert.ok(contrast(letra, fondo) >= 4.5, `${letra} sobre ${fondo}: ${contrast(letra, fondo)}`);
    }
  });
}

// U13-D, punto 3: en oscuro, de menos a más, cada paso es más claro. El
// contraste con negro crece con la luminancia.
test("la escala oscura sube en luminancia y su letra se lee en 100 puntos", () => {
  const pasos = esquema.carga.oscuro;
  for (let i = 1; i < pasos.length; i++) {
    assert.ok(contrast("#000000", pasos[i]!) > contrast("#000000", pasos[i - 1]!), pasos[i]);
  }
  const puntos = [...pasos, ...Array.from({ length: 100 }, (_, i) => along(pasos, (i + 0.5) / 100))];
  for (const fondo of puntos) assert.ok(contrast(letterOn(fondo), fondo) >= 4.5, fondo);
});

// U13-D, punto 4: los de las teclas en que no reposa nadie, del encargo.
const OTRAS = {
  claro: ["#ec9993", "#e5bc76", "#bce4a1", "#6dcfeb", "#bfe6f2", "#b2b2ba"],
  oscuro: ["#7f485d", "#5b492a", "#4c6b33", "#164974", "#3f6488", "#34343a"],
};

for (const tema of ["claro", "oscuro"] as const) {
  test(`las demás teclas tienen sus colores y su letra se lee (${tema})`, () => {
    const { letra, otras } = esquema.dedos[tema];
    assert.deepEqual(["LP", "LR", "LM", "LI", "RI", "LT"].map((d) => otras[d as "LP"]), OTRAS[tema]);
    assert.equal(otras.RP, otras.LP);
    assert.equal(otras.RT, otras.LT);
    for (const fondo of Object.values(otras)) assert.ok(contrast(letra, fondo) >= 4.5, fondo);
  });
}
