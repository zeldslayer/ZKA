/** Las filas elegidas, como tramos ordenados (sin el último número). */

export type Rango = [number, number];

export interface Seleccion {
  rangos: Rango[];
  /** Desde dónde se extiende con Mayús. */
  ancla: number;
  /** La última fila pulsada. */
  actual: number;
}

export const ninguna: Seleccion = { rangos: [], ancla: 0, actual: 0 };

export function pulsa(antes: Seleccion, fila: number, con: { mayus?: boolean; control?: boolean }): Seleccion {
  if (con.mayus) {
    const desde = Math.min(antes.ancla, fila);
    return { rangos: [[desde, Math.max(antes.ancla, fila) + 1]], ancla: antes.ancla, actual: fila };
  }
  if (con.control) {
    const estaba = contiene(antes, fila);
    const resto = antes.rangos.flatMap(([a, b]): Rango[] =>
      fila < a || fila >= b ? [[a, b]] : ([[a, fila], [fila + 1, b]] as Rango[]).filter(([x, y]) => x < y),
    );
    if (!estaba) resto.push([fila, fila + 1]);
    return { rangos: resto.sort((x, y) => x[0] - y[0]), ancla: fila, actual: fila };
  }
  return { rangos: [[fila, fila + 1]], ancla: fila, actual: fila };
}

export const contiene = (s: Seleccion, fila: number) => s.rangos.some(([a, b]) => fila >= a && fila < b);
export const cuantas = (s: Seleccion) => s.rangos.reduce((suma, [a, b]) => suma + b - a, 0);
