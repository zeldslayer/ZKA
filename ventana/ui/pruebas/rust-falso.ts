/**
 * Un Rust de mentira para las pruebas de los flujos: contesta con retraso y sin
 * orden propio, como el de verdad. Las letras son `id -> texto`.
 */
import { creaApi, type Edit, type Invoca } from "../src/api.ts";
import { borradores, type Sitio } from "../src/borradores.ts";
import { flujos, type Boton, type Fila } from "../src/flujos.ts";
import { es } from "../src/textos/es.ts";

export const sitio = (tecla: string): Sitio => ({ tecla, capa: null, nivel: "plain" });
export const texto = (valor: string) => ({ clase: "text" as const, valor });

export function monta(respuestas: (string | null)[] = []) {
  const rust = {
    letras: { C01: "a", C02: "s" } as Record<string, string>,
    disco: { C01: "a", C02: "s" } as Record<string, string>,
    sucio: false,
    cerrada: false,
    importando: false,
    /** El proyecto quedó a medias. */
    aMedias: false,
    recuperado: false,
    /** La importación acabó antes de poder cancelarla. */
    yaGuardada: false,
    abierto: "mio",
    ordenes: [] as string[],
    copias: [] as string[],
    /** Lo que contesta `save`, si no es que sí. */
    problema: null as { kind: string; message: string } | null,
    /** Milisegundos que tarda cada orden. */
    tarda: { edit: 20, save: 1 } as Record<string, number>,
  };
  const hace = (orden: string, datos: Record<string, unknown>): unknown => {
    switch (orden) {
      case "edit": {
        const edit = datos.edit as Edit;
        if ("set_dead" in edit) throw { kind: "refused", message: "no es una marca" };
        if ("set_text" in edit) rust.letras[edit.set_text.key] = edit.set_text.text;
        if ("clear" in edit) rust.letras[edit.clear.key] = "";
        if ("swap" in edit) {
          const { one, other } = edit.swap;
          [rust.letras[one], rust.letras[other]] = [rust.letras[other]!, rust.letras[one]!];
        }
        rust.sucio = true;
        return undefined;
      }
      case "save":
        if (rust.problema) throw rust.problema;
        rust.disco = { ...rust.letras };
        rust.sucio = false;
        return undefined;
      case "view":
        return { dirty: rust.sucio, name: rust.abierto };
      case "open_file":
        rust.abierto = "otro";
        rust.sucio = false;
        return [];
      case "recover":
      case "discard_recovery":
        rust.copias.push(`${orden} ${datos.id}`);
        return undefined;
      case "open_project":
        if (rust.aMedias) throw { kind: "interrupted", message: "quedó a medias; no borres «p.zka-journal»" };
        return { path: "/p.zka", targets: [] };
      case "recover_project":
        rust.aMedias = false;
        rust.recuperado = true;
        return datos.open ? { path: "/p.zka", targets: [] } : null;
      case "cancel_import":
        rust.importando = false;
        return true;
      case "stop_import":
        rust.importando = false;
        return rust.yaGuardada;
      case "quit":
        rust.cerrada = true;
        return undefined;
      default:
        return undefined;
    }
  };
  const invoke: Invoca = <T>(orden: string, datos?: unknown) =>
    new Promise<T>((bien, mal) => {
      setTimeout(() => {
        rust.ordenes.push(orden);
        try {
          bien(hace(orden, (datos ?? {}) as Record<string, unknown>) as T);
        } catch (error) {
          mal(error);
        }
      }, rust.tarda[orden] ?? 1);
    });

  const api = creaApi(invoke);
  const lista = borradores({ envia: api.edit, motivo: (e) => (e as { message: string }).message, falta: () => "falta algo" });
  const visto = { avisos: [] as string[], preguntas: [] as string[], ensenado: [] as string[], repintados: 0, repintadoAlPreguntar: [] as boolean[], filas: [] as Fila[][], botones: [] as Boton[][], detalles: [] as string[][] };
  const flujo = flujos({
    api,
    borradores: lista,
    textos: es,
    pregunta: async (titulo, _mensaje, botones, filas) => {
      visto.botones.push(botones);
      if (filas) visto.filas.push(filas);
      visto.preguntas.push(titulo);
      visto.repintadoAlPreguntar.push(visto.repintados > 0);
      return respuestas.shift() ?? null;
    },
    avisa: (dicho, _error, detalles) => {
      visto.avisos.push(dicho);
      if (detalles) visto.detalles.push(detalles);
    },
    ensena: (b) => void visto.ensenado.push(`${b.sitio.tecla}: ${b.error}`),
    importando: () => rust.importando,
    reinicia: () => {},
    refresca: () => void visto.repintados++,
  });
  return { rust, api, lista, flujo, visto };
}
