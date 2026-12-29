/** Un patrón para leerlo: lo que no se ve lleva su signo y su nombre. */

/** Los signos que se dibujan; el resto se escribe con su código. */
export type Signo = "espacio" | "enter" | "tabulador";

export type Trozo = { texto: string } | { signo: Signo | null; codigo: string };

const DIBUJADOS: Record<string, Signo> = { "U+0020": "espacio", "U+000A": "enter", "U+0009": "tabulador" };

/**
 * Rust escribe el espacio como `␠` y lo invisible como `[U+000A]`; un `␠` de
 * verdad llega como `[U+2420]`. No se confunde con texto: un patrón tiene como
 * mucho tres grafemas y `[U+000A]` escrito tendría ocho.
 */
export function trozos(patron: string): Trozo[] {
  return patron
    .split(/(␠|\[U\+[0-9A-F]{4,6}\])/)
    .filter((parte) => parte !== "")
    .map((parte) => {
      const codigo = parte === "␠" ? "U+0020" : /^\[(U\+[0-9A-F]{4,6})\]$/.exec(parte)?.[1];
      return codigo ? { signo: DIBUJADOS[codigo] ?? null, codigo } : { texto: parte };
    });
}

/** Los nombres de lo que no se ve, en su orden; de lo que no tiene, nada. */
export function nombresDe(patron: string, nombres: Record<string, string>): string[] {
  return trozos(patron).flatMap((trozo) => ("codigo" in trozo && nombres[trozo.codigo]) || []);
}
