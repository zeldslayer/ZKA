/**
 * «Nuevo teclado…»: qué se ha pedido y qué se enseña. Lo que se puede elegir y
 * lo que sale lo dice Rust; aquí solo se ordena lo pedido.
 */
import { cola } from "./cola.ts";

export interface Elegido {
  shape: string;
  size: string;
  letters: string;
}
export interface Opcion {
  kind: "shape" | "size" | "letters";
  name: string;
}

export type Contesta<V> = (choice: Elegido | null, pick: Opcion | null, search: string) => Promise<V>;

/** Lo que de la respuesta hace falta aquí. */
export interface Vista {
  choice: Elegido;
  changed: string | null;
  found?: (Opcion & { refusal: string | null })[] | null;
}

/** `inicial` es lo elegido al abrir; sin ello, lo dice Rust. */
export function eleccion<V extends Vista>(pide: Contesta<V>, falla: (error: unknown) => void = () => {}, inicial: Elegido | null = null) {
  const enOrden = cola();
  const escuchan = new Set<() => void>();
  let actual: { vista: V | null; changed: string | null; busqueda: string } = { vista: null, changed: null, busqueda: "" };
  let elegido = inicial;
  let ultimo = 0;

  const publica = (cambio: Partial<typeof actual>) => {
    actual = { ...actual, ...cambio };
    escuchan.forEach((escucha) => escucha());
  };

  /** Solo vale el último pedido; lo elegido se manda siempre. */
  function pedir(pick: Opcion | null) {
    const numero = ++ultimo;
    void enOrden(async () => {
      if (!pick && numero !== ultimo) return;
      const vista = await pide(elegido, pick, actual.busqueda);
      elegido = vista.choice;
      if (pick) publica({ changed: vista.changed });
      if (numero === ultimo) publica({ vista });
    }).catch(falla);
  }

  /**
   * Intro en el buscador: elige lo primero que se pueda de lo que se halla con
   * lo escrito al pulsarlo, aunque aún no se haya visto.
   */
  function eligePrimero() {
    const numero = ++ultimo;
    const buscado = actual.busqueda;
    void enOrden(async () => {
      let vista = await pide(elegido, null, buscado);
      const primera = vista.found?.find((opcion) => opcion.refusal === null);
      if (primera) {
        vista = await pide(elegido, { kind: primera.kind, name: primera.name }, buscado);
        elegido = vista.choice;
        publica({ changed: vista.changed });
      }
      if (numero === ultimo) publica({ vista });
    }).catch(falla);
  }

  return {
    eligePrimero,
    abre: () => pedir(null),
    busca(busqueda: string) {
      publica({ busqueda });
      pedir(null);
    },
    elige: (pick: Opcion) => pedir(pick),
    foto: () => actual,
    suscribe(escucha: () => void) {
      escuchan.add(escucha);
      return () => void escuchan.delete(escucha);
    },
  };
}

export type Eleccion<V extends Vista> = ReturnType<typeof eleccion<V>>;

/**
 * La posición a la que lleva una tecla en una lista de `total`: -1 si se sale
 * por arriba y `null` si la tecla no mueve.
 */
export function paso(tecla: string, desde: number, total: number): number | null {
  if (tecla === "ArrowDown") return Math.min(desde + 1, total - 1);
  if (tecla === "ArrowUp") return desde - 1;
  if (tecla === "Home") return 0;
  if (tecla === "End") return total - 1;
  return null;
}
