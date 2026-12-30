/** En qué parte de una lista con índice se está. */

/** Lo que puede faltar para llegar al título y ya estar en la parte. */
const MARGEN = 8;

/**
 * El número de la parte a la vista. `inicios` es dónde empieza cada una,
 * `desplazado` lo que se ha bajado, `maximo` lo que se puede bajar y `pedida`
 * la última elegida en el índice: abajo hay partes que no llegan arriba, y se
 * marca la pedida mientras no se mueva de donde ella llevó.
 */
export function parteALaVista(inicios: readonly number[], desplazado: number, maximo: number, pedida: number | null): number {
  if (pedida !== null && Math.abs(desplazado - Math.min(inicios[pedida] ?? 0, maximo)) <= 1) return pedida;
  if (maximo > 0 && desplazado >= maximo - 1) return inicios.length - 1;
  return Math.max(0, inicios.filter((inicio) => inicio <= desplazado + MARGEN).length - 1);
}
