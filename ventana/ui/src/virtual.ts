/**
 * La altura de una tabla de filas virtuales. El navegador no admite un elemento
 * de cualquier alto: pasado `maximo`, la barra de desplazamiento recorre las
 * filas a escala.
 */

export interface Lista {
  total: number;
  /** Alto de una fila, en px. */
  fila: number;
  /** Alto de lo que se ve. */
  vista: number;
  /** El mayor alto que se da al elemento. */
  maximo: number;
}

export interface Tramo {
  desde: number;
  /** La primera que ya no se pinta. */
  hasta: number;
  /** Dónde va la primera dentro del elemento, en px. */
  arriba: number;
}

export const alturaDe = (l: Lista) => Math.min(l.total * l.fila, l.maximo);

/** Cuántos px de filas pasan por cada px de la barra. */
function escala(l: Lista): number {
  const barra = alturaDe(l) - l.vista;
  return barra > 0 ? (l.total * l.fila - l.vista) / barra : 1;
}

export function tramoVisible(l: Lista, desplazado: number): Tramo {
  const virtual = desplazado * escala(l);
  const desde = Math.floor(virtual / l.fila);
  const hasta = Math.min(l.total, desde + Math.ceil(l.vista / l.fila) + 1);
  return { desde, hasta, arriba: desplazado - (virtual - desde * l.fila) };
}

/** La posición de la barra que pone `fila` arriba. */
export function scrollDe(l: Lista, fila: number): number {
  const tope = Math.max(0, alturaDe(l) - l.vista);
  return Math.min(tope, Math.max(0, (fila * l.fila) / escala(l)));
}

const porPagina = (l: Lista) => Math.max(1, Math.floor(l.vista / l.fila));

/** La fila a la que lleva una tecla; `null` si no mueve. */
export function filaTras(tecla: string, fila: number, l: Lista): number | null {
  const pagina = porPagina(l);
  const pasos: Record<string, number> = {
    Home: -l.total,
    End: l.total,
    PageUp: -pagina,
    PageDown: pagina,
    ArrowUp: -1,
    ArrowDown: 1,
  };
  const paso = Object.hasOwn(pasos, tecla) ? pasos[tecla]! : null;
  return paso === null ? null : Math.max(0, Math.min(l.total - 1, fila + paso));
}

/** La posición de la barra con la que `fila` se ve entera, moviendo lo menos. */
export function aLaVista(l: Lista, fila: number, desplazado: number): number {
  const primera = (desplazado * escala(l)) / l.fila;
  if (fila < primera) return scrollDe(l, fila);
  const ultima = primera + l.vista / l.fila - 1;
  return fila > ultima ? scrollDe(l, fila - l.vista / l.fila + 1) : desplazado;
}

/** La primera fila que se ve entera. */
export function primeraEntera(l: Lista, desplazado: number): number {
  const primera = Math.ceil((desplazado * escala(l)) / l.fila - 1e-6);
  return Math.max(0, Math.min(l.total - 1, primera));
}
