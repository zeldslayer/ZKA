import { test } from "node:test";
import assert from "node:assert/strict";
import { mapaDeAntes, columnaDeDiferencia, diferenciaEscrita, avanceEscrito, casillasDeReposo, comoTexto, renglones, tituloDeCarga, rayas, notaDeNivel, deMuerta, alcancePedido, opcionesDeDedo, dedoEnLaLista, dedoElegido, claseDeDiferencia } from "../src/rotulos.ts";
import type { Dedo } from "../src/colores.ts";
import { es } from "../src/textos/es.ts";

// Punto 13.
test("en un teclado nunca guardado la diferencia es con lo que se abrió", () => {
  assert.equal(columnaDeDiferencia(null, es), "vs. al abrir");
  assert.equal(columnaDeDiferencia("/x/mio.json", es), "vs. guardado");
});

// Punto 11.
test("el mapa de carga se atenúa mientras sus cifras son de antes", () => {
  assert.equal(mapaDeAntes("carga", false), true);
  assert.equal(mapaDeAntes("carga", true), false);
  assert.equal(mapaDeAntes("dedo", false), false);
});

// U14-B, punto 7: toda diferencia cabe en una línea.
test("la que no llega al último decimal se escribe «<0,01» con su signo y se lee entera", () => {
  assert.deepEqual(diferenciaEscrita("menos de −0,01 pp"), { escrita: "−<0,01 pp", leida: "menos de −0,01 pp" });
  assert.deepEqual(diferenciaEscrita("menos de +0,01"), { escrita: "+<0,01", leida: "menos de +0,01" });
  assert.deepEqual(diferenciaEscrita("+0,82 pp"), { escrita: "+0,82 pp", leida: null });
});

test("el avance no cambia de largo cuando la cifra es redonda", () => {
  assert.deepEqual(avanceEscrito(12_000_000, 31_250_000), { leido: "12,0 MB", total: "31,3 MB" });
  assert.deepEqual(avanceEscrito(12_100_000, 31_250_000), { leido: "12,1 MB", total: "31,3 MB" });
  // Todo en la unidad del total.
  assert.deepEqual(avanceEscrito(0, 2_000_000), { leido: "0,0 MB", total: "2,0 MB" });
  assert.deepEqual(avanceEscrito(1500, 20_000), { leido: "1,5 kB", total: "20,0 kB" });
  for (const total of [900, 20_000, 999_949, 31_250_000, 1_234_567_890]) {
    const ancho = avanceEscrito(total, total).total.length;
    for (let i = 0; i <= 200; i += 1) assert.ok(avanceEscrito((total * i) / 200, total).leido.length <= ancho);
  }
});

test("cada pulgar tiene su casilla en la tecla que comparten", () => {
  const de = (casillas: ReturnType<typeof casillasDeReposo>) => casillas.map(({ de, reposa }) => ({ de, reposa }));
  assert.deepEqual(de(casillasDeReposo("RT", true, ["RT"])), [{ de: "LT", reposa: false }, { de: "RT", reposa: true }]);
  assert.deepEqual(de(casillasDeReposo("LP", false, ["LP"])), [{ de: "LP", reposa: true }]);
  assert.deepEqual(de(casillasDeReposo(null, false, [])), [{ de: null, reposa: false }]);
});

// Q173: un reposo solo se mueve. La marcada no cambia pero sigue recibiendo el
// foco; la que se apaga del todo es la de una tecla sin dedo.
test("la casilla marcada queda bloqueada y la de una tecla sin dedo, apagada", () => {
  const de = (dedo: "LT" | "RT" | "LP" | null, compartida: boolean, reposan: string[]) =>
    casillasDeReposo(dedo, compartida, reposan).map((c) => [c.fija, c.apagada]);
  const libre = [false, false];
  const fija = [true, false];
  assert.deepEqual(de("RT", true, ["RT"]), [libre, fija]);
  assert.deepEqual(de("RT", true, ["LT", "RT"]), [fija, fija]);
  assert.deepEqual(de("LP", false, []), [libre]);
  assert.deepEqual(de(null, false, []), [[false, true]]);
});

test("las filas copiadas, una por línea y con tabuladores", () => {
  const filas = [{ pattern: "de", cells: ["12", "3,40", "1,00"] }, { pattern: "␠a", cells: ["7", "—", "0,50"] }];
  assert.equal(comoTexto(filas), "de\t12\t3,40\t1,00\n␠a\t7\t—\t0,50\n");
});

test("el porcentaje de una tecla estrecha se encoge hasta caber entero", async () => {
  const { cuerpoDeParte } = await import("../src/rotulos.ts");
  // «100,00 %» mide 4,766 em en una letra ancha; la tecla pintada, w·60 − 5.
  for (const [w, h] of [[1, 1], [0.75, 1], [0.5, 0.5], [2, 1]] as const) {
    const cuerpo = cuerpoDeParte("100,00 %", w, h);
    assert.ok(cuerpo * 4.766 <= w * 60 - 5, `${w}: ${cuerpo}`);
    assert.ok(cuerpo <= 10);
  }
  assert.equal(cuerpoDeParte("100,00 %", 1, 1), 10);
});

test("sin cifras de carga se pide solo lo que falta", async () => {
  const { sinCarga } = await import("../src/rotulos.ts");
  const { es } = await import("../src/textos/es.ts");
  assert.equal(sinCarga(false, false, es.leyenda), "Sin cifras de carga: abre un proyecto y elige un texto.");
  assert.equal(sinCarga(true, false, es.leyenda), "Sin cifras de carga: elige un texto.");
  assert.equal(sinCarga(true, true, es.leyenda), "Sin cifras de carga todavía.");
});

// U13-C: en un 100 % a 1280×720, «Bloq Despl» en una línea no se lee.
test("un rótulo de dos palabras que quedaría pequeño va en dos líneas", () => {
  assert.deepEqual(renglones("Bloq Despl", 1), { lineas: ["Bloq", "Despl"], cuerpo: 15 });
  assert.deepEqual(renglones("Bloq Num", 1), { lineas: ["Bloq", "Num"], cuerpo: 15 });
  // Lo que cabe bien se queda como estaba.
  assert.deepEqual(renglones("Re Pág", 1), { lineas: ["Re Pág"], cuerpo: 48 / (0.6 * 6) });
  assert.deepEqual(renglones("Backspace", 2), { lineas: ["Backspace"], cuerpo: 15 });
  assert.deepEqual(renglones("a", 1), { lineas: ["a"], cuerpo: 23 });
});

// U13-C, correcciones 4.
test("F1 a F12 van con la misma letra", () => {
  const cuerpos = Array.from({ length: 12 }, (_, i) => renglones(`F${i + 1}`, 1).cuerpo);
  assert.deepEqual(cuerpos, Array(12).fill(15));
  // Una letra o un signo doble siguen grandes.
  assert.equal(renglones("ç", 1).cuerpo, 23);
});

test("al olvidar se dice que se olvida también la última elección", () => {
  assert.match(es.dialogo.olvidar, /elección/);
});

// La frase de lo que se ve llega escrita de Rust (encargo U13-D, punto 2).
test("la leyenda de carga dice qué se mira", () => {
  assert.equal(tituloDeCarga({ visible_note: null }, es), "Color por carga, en % de las pulsaciones");
  const nota = "Solo base, Shift: 17,34 % de las pulsaciones";
  assert.equal(tituloDeCarga({ visible_note: nota }, es), nota);
});

// U13-D, punto 4, en unidades del dibujo (60 por tecla): 20 de ancho y 4 de
// alto, a 13 del borde inferior; en el mapa de calor, 3 de alto y a 10.
test("la raya de reposo, centrada bajo la letra", () => {
  const una = { x: 2.25, y: 2.5, h: 1, rests: ["LP" as const] };
  assert.deepEqual(rayas(una, false), [{ x: 125, y: 167, width: 20, height: 4 }]);
  assert.deepEqual(rayas(una, true), [{ x: 125, y: 170, width: 20, height: 3 }]);
  assert.deepEqual(rayas({ ...una, rests: [] }, false), []);
});

// Con dos, una a cada lado del centro, y caben en una tecla de una unidad.
test("con dos pulgares, dos rayas", () => {
  const dos = rayas({ x: 0.5, y: 0.5, h: 1, rests: ["LT" as const, "RT" as const] }, false);
  assert.deepEqual(dos.map((r) => [r.x, r.x + r.width]), [[8, 28], [32, 52]]);
});

// Las frases del encargo U13-D, punto 6.
test("el panel dice por qué algo va en cursiva", () => {
  const nivel = { kind: "text" as const, origin: "explicit" as const, value: "a" };
  assert.equal(notaDeNivel({ ...nivel, origin: "implicit", value: "A" }, es.panel), "En cursiva: sale sola de su letra, no la has puesto tú.");
  assert.equal(notaDeNivel({ ...nivel, kind: "label", value: "Fn" }, es.panel), "En cursiva: es un rótulo, no escribe nada.");
  assert.equal(notaDeNivel(nivel, es.panel), null);
  assert.equal(notaDeNivel({ ...nivel, origin: "silenced", value: null, kind: "empty" }, es.panel), es.panel.anulada);
  assert.equal(notaDeNivel({ ...nivel, value: " " }, es.panel), es.panel.espacio);
});

// Tinta medida en Chromium con Noto Sans, en unidades del dibujo desde el centro
// de cada texto: el signo más alto (¯) y el más bajo (¸) de los trece, a cuerpo
// 23; «muerta» y el porcentaje, a cuerpo 10.
test("en el mapa de calor, ningún signo de tecla muerta toca «muerta» ni el porcentaje", () => {
  const { nombre, signo, cuerpo } = deMuerta(1, true);
  const porcentaje = 0.2 * 60;
  const techo = signo - (10.5 * cuerpo) / 23;
  const suelo = signo + (13.5 * cuerpo) / 23;
  assert.ok(techo - (nombre + 4) >= 2, `arriba ${techo - (nombre + 4)}`);
  assert.ok(porcentaje - 3.9 - suelo >= 2, `abajo ${porcentaje - 3.9 - suelo}`);
  // Y «muerta» no se sale de la tecla, cuyo borde de arriba está a 27,5.
  assert.ok(nombre - 2.5 >= -27.5 + 2);
});

test("fuera del mapa de calor se piden todas las pulsaciones", () => {
  assert.equal(alcancePedido("dedo", "visible"), "all");
  assert.equal(alcancePedido("dedo", "all"), "all");
  assert.equal(alcancePedido("carga", "visible"), "visible");
  assert.equal(alcancePedido("carga", "all"), "all");
});

test("«LSB desde» va de 0,25 a 3 u de cuarto en cuarto, en centésimas", async () => {
  const { umbralesDeLsb } = await import("../src/rotulos.ts");
  const umbrales = umbralesDeLsb();
  assert.equal(umbrales.length, 12);
  assert.deepEqual(umbrales.slice(0, 5), [
    { valor: 25, nombre: "0,25 u" },
    { valor: 50, nombre: "0,5 u" },
    { valor: 75, nombre: "0,75 u" },
    { valor: 100, nombre: "1 u" },
    { valor: 125, nombre: "1,25 u" },
  ]);
  assert.deepEqual(umbrales[11], { valor: 300, nombre: "3 u" });
});

// U14-A2 §4: «Los dos pulgares» es un valor más de la lista «Dedo».
test("los dos pulgares van en la lista tras el pulgar derecho", () => {
  const dedos = ["LP", "LR", "LM", "LI", "LT", "RT", "RI"].map((code) => ({ code: code as Dedo, name: code }));
  const lista = opcionesDeDedo(dedos, "Los dos");
  assert.deepEqual(lista.map((o) => o.value), ["LP", "LR", "LM", "LI", "LT", "RT", "ambos", "RI"]);
  assert.equal(lista[6]!.name, "Los dos");
});

test("la lista marca los dos en una compartida, sea de cuál pulgar", () => {
  assert.equal(dedoEnLaLista("LT", true), "ambos");
  assert.equal(dedoEnLaLista("RT", true), "ambos");
  assert.equal(dedoEnLaLista("RT", false), "RT");
  assert.equal(dedoEnLaLista(null, false), "");
});

test("elegir los dos la comparte y conserva el pulgar que tenía", () => {
  assert.deepEqual(dedoElegido("ambos", "RT"), { finger: "RT", shared: true });
  assert.deepEqual(dedoElegido("ambos", "LP"), { finger: "LT", shared: true });
  assert.deepEqual(dedoElegido("ambos", null), { finger: "LT", shared: true });
  // Un dedo solo deja de compartirla.
  assert.deepEqual(dedoElegido("LT", "RT"), { finger: "LT", shared: false });
  assert.deepEqual(dedoElegido("", "RT"), { finger: null, shared: false });
});

// U14-A2 §6 (Q184).
test("igual, distinta o sin comparación, según lo que escribe Rust", () => {
  for (const igual of ["0 pp", "0 u", "0"]) assert.equal(claseDeDiferencia(igual), "igual", igual);
  // Lo que se redondea a cero no es «sin cambio».
  for (const distinta of ["+0,82 pp", "−100,00 pp", "menos de +0,01 pp", "menos de −0,01 u", "0,50 u", "−0,01 pp"]) {
    assert.equal(claseDeDiferencia(distinta), "distinta", distinta);
  }
  assert.equal(claseDeDiferencia(null), "no-comparable");
});
