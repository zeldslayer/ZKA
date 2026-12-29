/**
 * «Importar textos…»: lo que se va eligiendo, lo que falta y en qué está. Las
 * rutas no están aquí: las guarda Rust, y aquí solo lo que se enseña de ellas.
 */

import type { Target } from "./api.ts";

/** Lo elegido con el diálogo de archivos, para enseñarlo. */
export interface Fuentes {
  /** El número que Rust le ha dado a la elección. */
  id: number;
  archivos: number;
  nombre: string;
  carpeta: boolean;
}

/** Un proyecto elegido: su número en Rust y su nombre. */
export interface Eleccion {
  id: number;
  nombre: string;
}

export type Destino = "open" | "new" | "existing";
export type Unidad = "file" | "line";

export interface Formulario {
  destino: Destino;
  archivoNuevo: Eleccion | null;
  archivoExistente: Eleccion | null;
  /** Los corpus del que ya existe, a los que se puede añadir. */
  corporaExistente: Target[];
  fuentes: Fuentes | null;
  corpus: "new" | "add";
  nombre: string;
  /** El corpus al que añadir: su nombre real, no el que se enseña. */
  anadirA: Target | null;
  unidad: Unidad | null;
  codificacion: "auto" | "utf-8" | "utf-16le" | "utf-16be" | "windows-1252";
  sustituir: boolean;
  familias: string[];
  quitar: string;
  cortar: string;
  particiones: string;
  huellas: boolean;
}

export const FAMILIAS = ["n1", "n2", "n3", "s1", "s2", "s3"];

export function inicial(hayProyecto: boolean): Formulario {
  return {
    destino: hayProyecto ? "open" : "new",
    archivoNuevo: null,
    archivoExistente: null,
    corporaExistente: [],
    fuentes: null,
    corpus: "new",
    nombre: "",
    anadirA: null,
    unidad: null,
    codificacion: "auto",
    sustituir: false,
    familias: FAMILIAS.slice(0, 4),
    quitar: "",
    cortar: "",
    particiones: "",
    huellas: true,
  };
}

/** A un corpus solo se añade en un proyecto que ya existe. */
export const anade = (f: Formulario) =>
  f.corpus === "add" && (f.destino === "open" || (f.destino === "existing" && f.corporaExistente.length > 0));

export type Falta = "proyecto" | "archivos" | "nombre" | "corpus" | "unidad" | "familias" | "particiones" | "quitar" | "cortar";

export function falta(f: Formulario): Falta[] {
  const faltan: [Falta, boolean][] = [
    ["proyecto", (f.destino === "new" && !f.archivoNuevo) || (f.destino === "existing" && !f.archivoExistente)],
    ["archivos", !f.fuentes],
    ["nombre", !anade(f) && f.nombre.trim() === ""],
    ["corpus", anade(f) && f.anadirA === null],
    ["unidad", f.unidad === null],
    ["familias", !anade(f) && f.familias.length === 0],
    ["particiones", !anade(f) && particiones(f) === undefined],
    ["quitar", !anade(f) && entendido(f.quitar).mal !== null],
    ["cortar", !anade(f) && entendido(f.cortar).mal !== null],
  ];
  return faltan.filter(([, si]) => si).map(([cual]) => cual);
}

/** `null` son las de siempre; `undefined`, que no vale. */
function particiones(f: Formulario): number | null | undefined {
  const escrito = f.particiones.trim();
  if (escrito === "") return null;
  const n = Number(escrito);
  return /^\d+$/.test(escrito) && n >= 1 && n <= 65536 ? n : undefined;
}

const grafemas = (escrito: string) => [...new Intl.Segmenter().segment(escrito)].map((s) => s.segment);

/**
 * Lo que se entiende en «quitar» y «cortar»: los caracteres escritos y, para
 * los que no se pueden escribir, `U+` con 4 a 6 cifras hexadecimales. `mal` es
 * el primer `U+` que no vale.
 */
export function entendido(escrito: string): { grafemas: string[]; mal: string | null } {
  const lista: string[] = [];
  let mal: string | null = null;
  let desde = 0;
  for (const hallado of escrito.matchAll(/[Uu]\+([0-9A-Fa-f]*)/g)) {
    // «U +» o «u+» solo cuentan si van juntos; el resto son caracteres.
    lista.push(...grafemas(escrito.slice(desde, hallado.index)));
    desde = hallado.index + hallado[0].length;
    const cifras = hallado[1]!;
    const numero = parseInt(cifras, 16);
    if (cifras.length >= 4 && cifras.length <= 6 && numero <= 0x10ffff && (numero < 0xd800 || numero > 0xdfff)) lista.push(String.fromCodePoint(numero));
    else mal ??= escrito.slice(hallado.index).split(/[\s,;]/)[0]!;
  }
  lista.push(...grafemas(escrito.slice(desde)));
  return { grafemas: [...new Set(lista)], mal };
}

/** Cómo se enseña un grafema de los entendidos. */
export function nombrado(grafema: string, coma: string): string {
  if (grafema === ",") return coma;
  if (grafema === " ") return "␠";
  if (!/^[\p{C}\p{Z}\p{M}\p{Default_Ignorable_Code_Point}]+$/u.test(grafema)) return grafema;
  return [...grafema].map((c) => `U+${c.codePointAt(0)!.toString(16).toUpperCase().padStart(4, "0")}`).join(" ");
}

export type Peticion = {
  destination: Destino;
  /** El número del proyecto elegido; con el abierto no hace falta. */
  project: number | null;
  /** El número de los archivos o la carpeta. */
  sources: number;
  migrate: boolean;
  unit: Unidad;
  into: Record<string, unknown>;
  encoding: string;
  replace_invalid: boolean;
};

/** Lo que se manda importar; `null` si falta algo. */
export function peticion(f: Formulario, migrar: boolean): Peticion | null {
  if (falta(f).length > 0) return null;
  const into = anade(f)
    ? { add: { name: f.anadirA!.name, version: f.anadirA!.version } }
    : {
        new: {
          name: f.nombre.trim(),
          families: f.familias,
          remove: entendido(f.quitar).grafemas,
          boundary: entendido(f.cortar).grafemas,
          partitions: particiones(f),
          fingerprints: f.huellas,
        },
      };
  const elegido = f.destino === "new" ? f.archivoNuevo : f.destino === "existing" ? f.archivoExistente : null;
  return { destination: f.destino, project: elegido?.id ?? null, sources: f.fuentes!.id, migrate: migrar, unit: f.unidad!, into, encoding: f.codificacion, replace_invalid: f.sustituir };
}

/** Cómo va o cómo acabó, y el proyecto al que ha pasado la ventana. */
export interface Avance {
  state: "idle" | "reading" | "writing" | "cancelled" | "failed" | "done";
  read: number;
  total: number;
  message: string | null;
  summary: string | null;
  warnings: string[];
  project: { path: string; targets: Target[]; chosen: Target } | null;
}

export interface SalidasImportar {
  /** Contesta el número del proyecto en que se importa. */
  empieza: (peticion: Peticion) => Promise<number>;
  /** Pregunta si se convierte un proyecto de una versión anterior. */
  convertir: (mensaje: string) => Promise<boolean>;
  /** Ofrece recuperar un proyecto que quedó a medias, y lo recupera. */
  recuperar: (mensaje: string) => Promise<boolean>;
  motivo: (error: unknown) => { kind: string; message: string };
}

export type Importador = ReturnType<typeof importador>;

export function importador(salidas: SalidasImportar) {
  const oyentes = new Set<() => void>();
  let estado = {
    abierto: false,
    form: inicial(false),
    error: null as string | null,
    enviando: false,
    avance: null as Avance | null,
  };
  const pon = (cambio: Partial<typeof estado>) => {
    estado = { ...estado, ...cambio };
    oyentes.forEach((oye) => oye());
  };
  /** El formulario se conserva tras un fallo o al cancelar la importación. */
  let conservar = false;
  /**
   * Lo que se pidió en la que está en marcha, y en la última que no acabó bien:
   * el formulario, el número del proyecto y el que estaba abierto al pedirlo.
   */
  interface Pedida {
    form: Formulario;
    proyecto: number;
    abierto: string | null;
  }
  let pedida: Pedida | null = null;
  let fallida: (Pedida & { error: string | null }) | null = null;
  /** El proyecto abierto cuando se abrió el diálogo. */
  let abiertoAhora: string | null = null;
  const enMarcha = () => estado.avance?.state === "reading" || estado.avance?.state === "writing";

  function abre(abierto: string | null) {
    abiertoAhora = abierto;
    const hayProyecto = abierto !== null;
    let form = conservar ? estado.form : inicial(hayProyecto);
    if (!hayProyecto && form.destino === "open") form = { ...form, destino: "new" };
    pon({ abierto: true, form, error: conservar ? estado.error : null });
  }

  function ponForm(cambio: Partial<Formulario>) {
    // El corpus elegido era del otro proyecto.
    const otro = (["destino", "archivoExistente"] as const).some((k) => k in cambio && cambio[k] !== estado.form[k]);
    pon({ form: { ...estado.form, ...(otro && { anadirA: null }), ...cambio } });
  }

  return {
    estado: () => estado,
    suscribe(oye: () => void) {
      oyentes.add(oye);
      return () => void oyentes.delete(oye);
    },
    enMarcha,
    abre,
    /** Vuelve al diálogo con lo que se pidió en la que no acabó bien. */
    corrige(abierto: string | null) {
      if (fallida) {
        conservar = true;
        let { form } = fallida;
        // Si desde entonces se ha abierto otro, «el abierto» ya no es aquel.
        if (form.destino === "open" && fallida.abierto !== abierto) {
          const nombre = fallida.abierto!.split(/[\\/]/).pop()!;
          const corporaExistente = form.anadirA ? [form.anadirA] : [];
          form = { ...form, destino: "existing", archivoExistente: { id: fallida.proyecto, nombre }, corporaExistente };
        }
        pon({ form, error: fallida.error });
      }
      abre(abierto);
    },
    cierra() {
      conservar = false;
      pon({ abierto: false, error: null });
    },
    pon: ponForm,
    /**
     * Deja elegido un proyecto que ya existe si se puede leer; `corpora` mira
     * sus textos, y es `null` si no se quiere recuperar el que quedó a medias.
     */
    async eligeExistente(elegido: Eleccion, corpora: () => Promise<Target[] | null>) {
      pon({ error: null });
      ponForm({ archivoExistente: elegido, corporaExistente: [] });
      const sigue = () => estado.form.archivoExistente?.id === elegido.id;
      try {
        const hallados = await corpora();
        if (sigue()) ponForm(hallados ? { corporaExistente: hallados } : { archivoExistente: null });
      } catch (error) {
        if (!sigue()) return;
        ponForm({ archivoExistente: null });
        pon({ error: salidas.motivo(error).message });
      }
    },
    async envia() {
      const form = estado.form;
      const abierto = abiertoAhora;
      let proyecto: number;
      let peticionActual = peticion(form, false);
      if (!peticionActual || estado.enviando || enMarcha()) return;
      pon({ enviando: true, error: null });
      for (;;) {
        try {
          proyecto = await salidas.empieza(peticionActual);
          break;
        } catch (error) {
          const { kind, message } = salidas.motivo(error);
          if (kind === "outdated" && !peticionActual.migrate) {
            if (await salidas.convertir(message)) {
              peticionActual = { ...peticionActual, migrate: true };
              continue;
            }
            return pon({ enviando: false });
          }
          if (kind !== "interrupted") return pon({ enviando: false, error: message });
          try {
            if (await salidas.recuperar(message)) continue;
          } catch (fallo) {
            return pon({ enviando: false, error: salidas.motivo(fallo).message });
          }
          return pon({ enviando: false });
        }
      }
      const avance: Avance = { state: "reading", read: 0, total: 0, message: null, summary: null, warnings: [], project: null };
      pedida = { form, proyecto, abierto };
      fallida = null;
      conservar = false;
      pon({ enviando: false, abierto: false, avance });
    },
    /** Lo que ha pasado, la primera vez que se sabe. */
    llega(avance: Avance): "hecho" | "fallo" | "cancelada" | null {
      if (!enMarcha()) return null;
      pon({ avance });
      if (avance.state === "done") {
        if (!estado.abierto) {
          conservar = false;
          pon({ form: inicial(avance.project !== null), error: null });
        }
        return "hecho";
      }
      if (avance.state !== "failed" && avance.state !== "cancelled") return null;
      fallida = { ...pedida!, error: avance.message };
      // Lo que se esté escribiendo en el diálogo no se toca.
      if (!estado.abierto) {
        conservar = true;
        pon({ form: pedida!.form, error: avance.message });
      }
      return avance.state === "failed" ? "fallo" : "cancelada";
    },
    /** Se quita la franja de lo que ya acabó. */
    olvidaAvance() {
      if (!enMarcha()) pon({ avance: null });
    },
  };
}
