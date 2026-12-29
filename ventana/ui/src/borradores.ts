/**
 * Lo escrito en el panel y aún no aplicado. Vive fuera de React: quien aplica,
 * deja o resuelve lee siempre lo que hay ahora, no lo que había al pintar.
 */
import type { Edit, LegendKind, Level } from "./api.ts";

export interface Sitio {
  tecla: string;
  capa: string | null;
  nivel: Level;
}
/** Lo que hay en el teclado debajo de un borrador. */
export interface Debajo {
  clase: LegendKind;
  valor: string;
}
export interface Borrador {
  sitio: Sitio;
  debajo: Debajo;
  clase: LegendKind;
  valor: string;
  /** El campo de texto se ha dejado vacío al escribir: es «Vacío». */
  vaciado?: boolean;
  /** Función de capa: se pide su nombre. */
  deCapa?: boolean;
  error?: string;
}

export const clave = (s: Sitio) => `${s.tecla}|${s.capa ?? ""}|${s.nivel}`;

export interface Salidas {
  envia: (edit: Edit) => Promise<void>;
  motivo: (error: unknown) => string;
  falta: (borrador: Borrador) => string;
}

class Falta extends Error {}

export type Borradores = ReturnType<typeof borradores>;

export function borradores(salidas: Salidas) {
  const oyentes = new Set<() => void>();
  let foto = 0;
  const cambiado = () => {
    foto++;
    oyentes.forEach((oye) => oye());
  };
  const mapa = new Map<string, Borrador>();
  const lista = {
    get: (cual: string) => mapa.get(cual),
    set(cual: string, b: Borrador) {
      mapa.set(cual, b);
      cambiado();
    },
    delete(cual: string) {
      if (mapa.delete(cual)) cambiado();
    },
    clear() {
      if (mapa.size === 0) return;
      mapa.clear();
      cambiado();
    },
  };
  const enVuelo = new Map<Borrador, Promise<Borrador | null>>();

  async function envia(cual: string, b: Borrador): Promise<Borrador | null> {
    const edit = edicion(b);
    try {
      if (!edit) throw new Falta();
      await salidas.envia(edit);
    } catch (error) {
      const rechazado = { ...b, error: error instanceof Falta ? salidas.falta(b) : salidas.motivo(error) };
      if (lista.get(cual) === b) lista.set(cual, rechazado);
      return rechazado;
    }
    const ahora = lista.get(cual);
    if (ahora === b) lista.delete(cual);
    // Se siguió escribiendo: eso está ahora sobre lo recién aplicado.
    else if (ahora) ahora.debajo = { clase: b.clase, valor: b.valor };
    return null;
  }
  const este = {
    teclea(sitio: Sitio, debajo: Debajo, valor: string) {
      const antes = lista.get(clave(sitio));
      const clase = antes?.clase ?? debajo.clase;
      const vaciado = (clase === "function" ? valor.trim() : valor) === "";
      // Lo mismo que había (o vaciar lo ya vacío) no es un borrador.
      if ((vaciado && debajo.clase === "empty") || (!vaciado && clase === debajo.clase && valor === debajo.valor)) {
        lista.delete(clave(sitio));
      } else {
        lista.set(clave(sitio), {
          sitio,
          debajo,
          clase: clase === "empty" ? "text" : clase,
          valor,
          vaciado,
          ...(antes?.deCapa && { deCapa: true }),
        });
      }
    },
    funcion(sitio: Sitio, debajo: Debajo, nombre: string) {
      lista.set(clave(sitio), { sitio, debajo, clase: "function", valor: nombre });
      return este.aplica(clave(sitio));
    },
    /** «Capa…»: queda a la espera del nombre. */
    otraCapa(sitio: Sitio, debajo: Debajo) {
      lista.set(clave(sitio), { sitio, debajo, clase: "function", valor: "", deCapa: true });
    },
    /** Hay con qué aplicarlo. */
    completo(cual: string): boolean {
      const b = lista.get(cual);
      return b !== undefined && edicion(b) !== null;
    },
    /** Si falta algo, queda como borrador hasta que se escriba. */
    elige(sitio: Sitio, debajo: Debajo, clase: LegendKind): Promise<Borrador | null> {
      const borrador = lista.get(clave(sitio));
      // De vuelta a lo de debajo desde una clase a la que no se escribió nada.
      if (borrador && clase === debajo.clase && borrador.valor === "" && !borrador.vaciado) {
        lista.delete(clave(sitio));
        return Promise.resolve(null);
      }
      const antes = borrador ?? debajo;
      // El nombre de una función no es texto, ni al revés.
      const valor = clase === "function" || antes.clase === "function" ? "" : antes.valor;
      lista.set(clave(sitio), { sitio, debajo, clase, valor });
      return este.completo(clave(sitio)) ? este.aplica(clave(sitio)) : Promise.resolve(null);
    },
    deja(cual: string) {
      lista.delete(cual);
    },
    hay: () => mapa.size > 0,
    suscribe(oye: () => void) {
      oyentes.add(oye);
      return () => void oyentes.delete(oye);
    },
    foto: () => foto,
    de: (cual: string) => lista.get(cual),
    /** Devuelve el borrador si se rechaza, con el motivo; se conserva. */
    aplica(cual: string): Promise<Borrador | null> {
      const b = lista.get(cual);
      if (!b) return Promise.resolve(null);
      let vuelo = enVuelo.get(b);
      if (!vuelo) {
        vuelo = envia(cual, b).finally(() => enVuelo.delete(b));
        enVuelo.set(b, vuelo);
      }
      return vuelo;
    },
    /** Un borrador es de lo que había debajo: si eso cambia, se descarta. */
    comprueba(sitio: Sitio, debajo: Debajo) {
      const b = lista.get(clave(sitio));
      if (b && !enVuelo.has(b) && (b.debajo.clase !== debajo.clase || b.debajo.valor !== debajo.valor)) {
        lista.delete(clave(sitio));
      }
    },
    descarta() {
      lista.clear();
    },
    /** Antes de seguir: todo lo escrito se aplica y se espera. */
    async resuelve(): Promise<Borrador | null> {
      // Otra vuelta si se escribió algo mientras se esperaba.
      while (mapa.size > 0) {
        const cual = mapa.keys().next().value!;
        const rechazado = await este.aplica(cual);
        if (rechazado) return rechazado;
      }
      return null;
    },
  };
  return este;
}

const FIJAS = { Shift: "shift", AltGr: "altgr", Caps: "caps", Enter: "enter" } as const;

/** La orden que lo aplica; `null` si le falta algo. */
function edicion(b: Borrador): Edit | null {
  const hueco = { key: b.sitio.tecla, layer: b.sitio.capa, level: b.sitio.nivel };
  if (b.clase === "empty" || b.vaciado) return { clear: hueco };
  if (b.clase === "function") {
    const nombre = b.valor.trim();
    if (nombre === "") return null;
    const fija = Object.hasOwn(FIJAS, nombre) ? FIJAS[nombre as keyof typeof FIJAS] : null;
    return { set_function: { ...hueco, function: fija ?? { layer: nombre } } };
  }
  if (b.valor === "") return null;
  switch (b.clase) {
    case "dead":
      return { set_dead: { ...hueco, mark: b.valor } };
    case "label":
      return { set_label: { ...hueco, label: b.valor } };
    case "text":
      return { set_text: { ...hueco, text: b.valor } };
  }
}
