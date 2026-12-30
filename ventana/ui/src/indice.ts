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

/** Una entrada del índice de «Ver todas» y las secciones que abarca. */
export interface Parte<S> {
  id: string;
  nombre: string;
  secciones: S[];
}

/** Las secciones que van en la parte de otra, sin entrada propia. */
const JUNTAS: Readonly<Record<string, string>> = { missing: "coverage", effort_pairs: "effort", effort_profiles: "effort" };

/**
 * Las partes en el orden en que llegan las secciones. Lo que no se puede
 * escribir va con la cobertura, y las parejas y los perfiles del esfuerzo, con él.
 */
export function partesDe<S extends { id: string; title: string }>(secciones: readonly S[], nombres: Readonly<Record<string, string>>): Parte<S>[] {
  const partes: Parte<S>[] = [];
  for (const seccion of secciones) {
    const suya = partes.find((parte) => parte.id === JUNTAS[seccion.id]);
    if (suya) suya.secciones.push(seccion);
    else partes.push({ id: seccion.id, nombre: nombres[seccion.id] ?? seccion.title, secciones: [seccion] });
  }
  return partes;
}
