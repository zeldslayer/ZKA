/** Dónde va lo que despliega un menú: dentro de la ventana, no de su columna. */

export interface Caja {
  left: number;
  right: number;
  bottom: number;
}

export interface Sitio {
  left: number;
  top: number;
  maxHeight: number;
}

/** Lo que se deja libre entre el desplegable y el borde de la ventana. */
const MARGEN = 8;

/** Debajo del botón y alineado con él; si no cabe a lo ancho, se corre. */
export function coloca(boton: Caja, ancho: number, ventana: { ancho: number; alto: number }): Sitio {
  const cabe = boton.left + ancho + MARGEN <= ventana.ancho;
  const left = cabe ? boton.left : Math.min(boton.right, ventana.ancho - MARGEN) - ancho;
  const top = boton.bottom + 4;
  return { left: Math.max(MARGEN, left), top, maxHeight: Math.max(0, ventana.alto - top - MARGEN) };
}
