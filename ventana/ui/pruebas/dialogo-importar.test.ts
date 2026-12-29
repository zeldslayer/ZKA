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
  este.abre("/p.zka");
  este.pon({ fuentes: { id: 1, archivos: 1, nombre: "a.txt", carpeta: false }, nombre: "mio", unidad: "file" });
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
  este.abre("/p.zka");
  assert.equal(este.estado().form.unidad, null);
  assert.equal(este.estado().form.fuentes, null);

  const otra = monta().este;
  await otra.envia();
  assert.equal(otra.llega(avance("cancelled")), "cancelada");
  otra.abre("/p.zka");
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

test("que acabe o falle una importación no toca lo escrito en el diálogo abierto", async () => {
  for (const final of [avance("done"), avance("failed", { message: "mal" }), avance("cancelled")]) {
    const { este } = monta();
    await este.envia();
    // Se prepara otra mientras tanto.
    este.abre("/p.zka");
    este.pon({ nombre: "la segunda", unidad: "line", quitar: "x" });
    const escrito = este.estado().form;
    este.llega(final);
    assert.equal(este.estado().abierto, true);
    assert.deepEqual(este.estado().form, escrito, final.state);
    assert.equal(este.estado().error, null, final.state);
  }
});

test("«Corregir…» recupera lo que se pidió en la que falló, aunque se haya preparado otra", async () => {
  const { este } = monta();
  await este.envia();
  este.abre("/p.zka");
  este.pon({ nombre: "la segunda", unidad: "line" });
  este.llega(avance("failed", { message: "a.txt, línea 3: mal" }));
  este.cierra();
  este.corrige("/p.zka");
  assert.equal(este.estado().abierto, true);
  assert.equal(este.estado().form.nombre, "mio");
  assert.equal(este.estado().form.unidad, "file");
  assert.equal(este.estado().error, "a.txt, línea 3: mal");
});

test("al cambiar de proyecto de destino se deja de tener elegido un corpus del otro", () => {
  const diario = { kind: "corpus" as const, name: "diario", version: 2, label: "diario@2" };
  const { este } = monta();
  este.pon({ corpus: "add", anadirA: diario });
  este.pon({ destino: "existing" });
  assert.equal(este.estado().form.anadirA, null);
  este.pon({ anadirA: diario });
  este.pon({ archivoExistente: { id: 2, nombre: "otro.zka" }, corporaExistente: [] });
  assert.equal(este.estado().form.anadirA, null);
});

test("lo que llega tarde de un proyecto ya no elegido no toca al que se eligió después", async () => {
  const { este } = monta();
  const diario = { kind: "corpus" as const, name: "diario", version: 1, label: "diario@1" };
  let llega!: (c: (typeof diario)[]) => void;
  let falla!: (e: unknown) => void;
  const lento = este.eligeExistente({ id: 2, nombre: "lento.zka" }, () => new Promise((bien) => (llega = bien)));
  const roto = este.eligeExistente({ id: 3, nombre: "roto.zka" }, () => new Promise((_, mal) => (falla = mal)));
  await este.eligeExistente({ id: 4, nombre: "b.zka" }, async () => []);
  llega([diario]);
  falla({ kind: "refused", message: "no es un proyecto" });
  await Promise.all([lento, roto]);
  assert.deepEqual(este.estado().form.archivoExistente, { id: 4, nombre: "b.zka" });
  assert.deepEqual(este.estado().form.corporaExistente, []);
  assert.equal(este.estado().error, null);
});
