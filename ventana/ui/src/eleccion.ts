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

export function eleccion<V extends { choice: Elegido; changed: string | null }>(pide: Contesta<V>, falla: (error: unknown) => void = () => {}) {
  const enOrden = cola();
  const escuchan = new Set<() => void>();
  let actual: { vista: V | null; changed: string | null; busqueda: string } = { vista: null, changed: null, busqueda: "" };
  let elegido: Elegido | null = null;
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

  return {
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

export type Eleccion<V extends { choice: Elegido; changed: string | null }> = ReturnType<typeof eleccion<V>>;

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
