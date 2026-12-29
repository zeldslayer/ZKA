import { test } from "node:test";
import assert from "node:assert/strict";
import { importador, type Avance, type Peticion } from "../src/importacion.ts";

const avance = (state: Avance["state"], mas: Partial<Avance> = {}): Avance => ({
  state, read: 0, total: 0, message: null, summary: null, warnings: [], project: null, ...mas,
});

/** Rust contesta a cada `empieza` con lo que toque: nada, o un problema. */
function monta(problemas: ({ kind: string; message: string } | null)[] = [], respuesta = true) {
  const recuperaciones: string[] = [];
  const enviadas: Peticion[] = [];
  const preguntas: string[] = [];
  const este = importador({
    empieza: async (p) => {
      enviadas.push(p);
      const problema = problemas.shift();
      if (problema) throw problema;
    },
    convertir: async (mensaje) => {
      preguntas.push(mensaje);
      return respuesta;
    },
    recuperar: async (mensaje) => {
      recuperaciones.push(mensaje);
      return respuesta;
    },
    motivo: (e) => e as { kind: string; message: string },
  });
  este.abre(true);
  este.pon({ fuentes: { archivos: 1, nombre: "a.txt", carpeta: false }, nombre: "mio", unidad: "file" });
  return { este, enviadas, preguntas, recuperaciones };
}

test("al empezar, el diálogo se quita y se ve el avance", async () => {
  const { este, enviadas } = monta();
  await este.envia();
  assert.equal(enviadas.length, 1);
  assert.equal(este.estado().abierto, false);
  assert.equal(este.estado().avance?.state, "reading");
});

test("si se rechaza antes de empezar, el diálogo se queda como estaba y lo dice", async () => {
  const { este } = monta([{ kind: "refused", message: "ese nombre ya está en uso: mio" }]);
  await este.envia();
  assert.equal(este.estado().abierto, true);
  assert.equal(este.estado().error, "ese nombre ya está en uso: mio");
  assert.equal(este.estado().form.nombre, "mio");
});

test("un proyecto de una versión anterior se convierte solo si se dice que sí", async () => {
  const viejo = { kind: "outdated", message: "es de una versión anterior" };
  const si = monta([viejo]);
  await si.este.envia();
  assert.deepEqual(si.preguntas, ["es de una versión anterior"]);
  assert.deepEqual(si.enviadas.map((p) => p.migrate), [false, true]);
  assert.equal(si.este.estado().abierto, false);

  const no = monta([viejo], false);
  await no.este.envia();
  assert.deepEqual(no.enviadas.map((p) => p.migrate), [false]);
  assert.equal(no.este.estado().abierto, true);
});

test("un fallo vuelve a abrir el diálogo como estaba, y se cuenta una sola vez", async () => {
  const { este } = monta();
  await este.envia();
  const fallo = avance("failed", { message: "a.txt, línea 3: no es UTF-8" });
  assert.equal(este.llega(fallo), "fallo");
  assert.equal(este.estado().error, "a.txt, línea 3: no es UTF-8");
  assert.equal(este.estado().form.unidad, "file");
  assert.equal(este.llega(fallo), null);
});

test("al acabar, el formulario se vacía; al cancelar, se conserva", async () => {
  const { este } = monta();
  await este.envia();
  assert.equal(este.llega(avance("writing")), null);
  assert.equal(este.llega(avance("done", { summary: "mio@1" })), "hecho");
  este.abre(true);
  assert.equal(este.estado().form.unidad, null);
  assert.equal(este.estado().form.fuentes, null);

  const otra = monta().este;
  await otra.envia();
  assert.equal(otra.llega(avance("cancelled")), "cancelada");
  otra.abre(true);
  assert.equal(otra.estado().form.nombre, "mio");
});

test("con una importación en marcha, el diálogo no empieza otra", async () => {
  const { este, enviadas } = monta();
  await este.envia();
  assert.equal(este.enMarcha(), true);
  await este.envia();
  assert.equal(enviadas.length, 1);
});

test("importar en un proyecto a medias ofrece recuperarlo antes, y solo entonces importa", async () => {
  const roto = { kind: "interrupted", message: "quedó a medias" };
  const si = monta([roto]);
  await si.este.envia();
  assert.deepEqual(si.recuperaciones, ["quedó a medias"]);
  assert.equal(si.enviadas.length, 2);
  assert.equal(si.este.estado().abierto, false);

  const no = monta([roto], false);
  await no.este.envia();
  assert.equal(no.enviadas.length, 1);
  assert.equal(no.este.estado().abierto, true);
});
