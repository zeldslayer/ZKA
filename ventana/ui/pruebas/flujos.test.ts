import { test } from "node:test";
import assert from "node:assert/strict";
import { monta, sitio, texto } from "./rust-falso.ts";
import { es } from "../src/textos/es.ts";

// A2: escribir y Ctrl+S.
test("guardar escribe lo que hay en el campo, no lo de antes", async () => {
  const { rust, lista, flujo, visto } = monta();
  lista.teclea(sitio("C01"), texto("a"), "x");
  await flujo.guarda();
  assert.equal(rust.disco.C01, "x");
  assert.deepEqual(rust.ordenes, ["edit", "save"]);
  assert.deepEqual(visto.avisos, [es.avisos.guardado]);
});

// A5: nunca «Guardado.» con algo sin aplicar.
test("con algo rechazado no se guarda, se lleva al campo y se dice por qué", async () => {
  const { rust, lista, flujo, visto } = monta();
  lista.teclea(sitio("C01"), { clase: "dead", valor: "´" }, "a");
  assert.equal(await flujo.guarda(), false);
  assert.deepEqual(rust.ordenes, ["edit"]);
  assert.deepEqual(visto.avisos, []);
  assert.deepEqual(visto.ensenado, ["C01: no es una marca"]);
});

// A3: cerrar con solo un borrador.
test("cerrar con solo un borrador pregunta", async () => {
  const { rust, lista, flujo, visto } = monta(["cancelar"]);
  lista.teclea(sitio("C01"), texto("a"), "x");
  await flujo.cierra();
  assert.deepEqual(visto.preguntas, [es.dialogo.cambiosTitulo]);
  assert.equal(rust.cerrada, false);
});

// A4: abrir con un borrador.
test("abrir con un borrador lo aplica y pregunta; al guardar, va al teclado de antes", async () => {
  const { rust, api, lista, flujo, visto } = monta(["guardar"]);
  lista.teclea(sitio("C01"), texto("a"), "x");
  await flujo.abre(api.openFile);
  assert.deepEqual(visto.preguntas, [es.dialogo.cambiosTitulo]);
  assert.equal(rust.disco.C01, "x");
  assert.equal(rust.abierto, "otro");
});

test("cancelar el cambio de teclado no abre nada", async () => {
  const { rust, api, lista, flujo } = monta(["cancelar"]);
  lista.teclea(sitio("C01"), texto("a"), "x");
  await flujo.abre(api.openFile);
  assert.equal(rust.abierto, "mio");
});

test("con una pregunta abierta, pedir cerrar otra vez no la sustituye", async () => {
  const { rust, lista, flujo, visto } = monta(["cancelar", "descartar"]);
  lista.teclea(sitio("C01"), texto("a"), "x");
  await Promise.all([flujo.cierra(), flujo.cierra()]);
  assert.equal(visto.preguntas.length, 1);
  assert.equal(rust.cerrada, false);
});

// A6 y punto 2: intercambiar, deshacer, rehacer y cambiar de tecla o de capa.
test("cambiar el teclado aplica antes lo escrito", async () => {
  const { rust, api, lista, flujo } = monta();
  lista.teclea(sitio("C01"), texto("a"), "x");
  await flujo.continua(() => api.edit({ swap: { one: "C01", other: "C02", layer: null, only: null } }));
  assert.deepEqual(rust.letras, { C01: "s", C02: "x" });
  assert.equal(lista.hay(), false);
});

test("con algo rechazado, ni se intercambia ni se cambia de tecla", async () => {
  const { rust, api, lista, flujo, visto } = monta();
  lista.teclea(sitio("C01"), { clase: "dead", valor: "´" }, "a");
  let seguido = false;
  await flujo.continua(async () => void (seguido = true));
  await flujo.continua(() => api.undo());
  assert.equal(seguido, false);
  assert.ok(!rust.ordenes.includes("undo"));
  assert.equal(visto.ensenado.length, 2);
});

test("lo aplicado antes de una pregunta ya se ve detrás de ella", async () => {
  const { lista, flujo, visto } = monta(["cancelar"]);
  lista.teclea(sitio("C01"), texto("a"), "x");
  await flujo.cierra();
  assert.deepEqual(visto.repintadoAlPreguntar, [true]);
});

test("si el archivo ya no existe, se dice eso y no que ha cambiado", async () => {
  const { rust, flujo, visto } = monta(["no"]);
  rust.problema = { kind: "missing", message: "el archivo ya no existe: mio.json" };
  assert.equal(await flujo.guarda(), false);
  assert.deepEqual(visto.preguntas, [es.dialogo.faltaTitulo]);
});

// Punto 9: se ofrecen todas, con nombre y hora, y lo ilegible se dice.
test("con varias copias se borra o se recupera la que se diga", async () => {
  const { rust, flujo, visto } = monta(["no:dos", "si:uno"]);
  const copia = (id: string, path: string | null) => ({ id, name: "iso", path, modified: Date.UTC(2026, 0, 2) });
  await flujo.recupera({ copies: [copia("dos", null), copia("uno", "mio.json")], unreadable: ["no se puede leer una copia: x"] });
  assert.deepEqual(rust.copias, ["discard_recovery dos", "recover uno"]);
  assert.deepEqual(visto.avisos, ["no se puede leer una copia: x"]);
  assert.equal(visto.filas[0]!.length, 2);
  assert.match(visto.filas[0]![1]!.texto, /«iso».*mio\.json.*2026/);
  assert.equal(visto.filas[1]!.length, 1);
});

test("olvidar avisa antes de lo que borra, y sin un sí no borra", async () => {
  const no = monta(["no"]);
  await no.flujo.olvida();
  assert.deepEqual(no.visto.preguntas, [es.dialogo.olvidarTitulo]);
  assert.ok(!no.rust.ordenes.includes("forget_recent"));
  const si = monta(["si"]);
  await si.flujo.olvida();
  assert.ok(si.rust.ordenes.includes("forget_recent"));
});

// Punto 10: los avisos de lo que se pierde no se recortan.
test("al exportar se ven todos los avisos, y que se ha exportado", async () => {
  const { flujo, visto } = monta();
  const perdidas = ["una", "dos", "tres", "cuatro", "cinco", "seis"];
  await flujo.exporta(async () => perdidas);
  assert.deepEqual(visto.avisos, [es.avisos.exportado]);
  assert.deepEqual(visto.detalles, [perdidas]);
});

// Encargo U13-B, paso 3: cerrar con una importación en marcha.
test("cerrar con una importación pregunta, y si se sigue importando no se cierra", async () => {
  const { rust, flujo, visto } = monta(["seguir"]);
  rust.importando = true;
  await flujo.cierra();
  assert.deepEqual(visto.preguntas, [es.dialogo.importandoTitulo]);
  assert.equal(rust.cerrada, false);
  assert.ok(!rust.ordenes.includes("cancel_import"));
});

test("si se cierra, antes se cancela la importación", async () => {
  const { rust, flujo } = monta(["cerrar"]);
  rust.importando = true;
  await flujo.cierra();
  assert.ok(rust.ordenes.indexOf("stop_import") < rust.ordenes.indexOf("quit"));
});

test("un proyecto a medias solo se recupera si se acepta, y entonces se abre", async () => {
  const no = monta([null]);
  no.rust.aMedias = true;
  assert.equal(await no.flujo.abreProyecto(no.api.openProject), null);
  assert.deepEqual(no.visto.preguntas, [es.dialogo.aMediasTitulo]);
  assert.equal(no.rust.recuperado, false);
  assert.deepEqual(no.visto.avisos, []);

  const si = monta(["si"]);
  si.rust.aMedias = true;
  assert.deepEqual(await si.flujo.abreProyecto(si.api.openProject), { path: "/p.zka", targets: [] });
  assert.equal(si.rust.recuperado, true);
});

test("«Cancelar y cerrar» cancela al momento, aunque la pregunta siguiente quede sin contestar", async () => {
  const { rust, lista, flujo, visto } = monta(["cerrar", "cancelar"]);
  rust.importando = true;
  lista.teclea(sitio("C01"), texto("a"), "x");
  await flujo.cierra();
  assert.deepEqual(visto.preguntas, [es.dialogo.importandoTitulo, es.dialogo.cambiosTitulo]);
  assert.equal(rust.importando, false);
  assert.ok(rust.ordenes.indexOf("stop_import") < rust.ordenes.indexOf("view"));
  assert.equal(rust.cerrada, false);
});

test("si la importación ya se había guardado, se dice antes de cerrar", async () => {
  const { rust, flujo, visto } = monta(["cerrar", "cerrar"]);
  rust.importando = true;
  rust.yaGuardada = true;
  await flujo.cierra();
  assert.deepEqual(visto.preguntas, [es.dialogo.importandoTitulo, es.dialogo.guardadaTitulo]);
  assert.equal(rust.cerrada, true);
});

// U13-C, revisión 8: un segundo Intro no guarda sin querer.
test("en la pregunta de cambios sin guardar el foco va a «Cancelar»", async () => {
  const { lista, flujo, visto } = monta(["cancelar"]);
  lista.teclea(sitio("C01"), texto("a"), "x");
  await flujo.cierra();
  assert.deepEqual(
    visto.botones[0]!.filter((boton) => boton.foco).map((boton) => boton.id),
    ["cancelar"],
  );
});
