/** Lo que la interfaz dice o atenúa según en qué esté el teclado. */
import type { TableRow } from "./api.ts";
import type { Colores } from "./componentes/Teclado.tsx";
import type { Textos } from "./textos/es.ts";

/** Sin archivo, lo «guardado» es lo que se abrió. */
export function columnaDeDiferencia(archivo: string | null, textos: Textos): string {
  return archivo === null ? textos.metricas.diferenciaAlAbrir : textos.metricas.diferencia;
}

export function mapaDeAntes(colores: Colores, vigente: boolean): boolean {
  return colores === "carga" && !vigente;
}

/** «menos de» aparte, que en una línea no cabe en la columna. */
export function partesDeDiferencia(delta: string): [string | null, string] {
  const [, antes, resto] = /^(menos de )?(.*)$/.exec(delta)!;
  return [antes ?? null, resto!];
}

/** Los bytes leídos, en kB o MB. */
export function bytes(n: number): string {
  const [valor, unidad] = n >= 1e6 ? [n / 1e6, "MB"] : [n / 1e3, "kB"];
  return `${valor.toLocaleString("es-ES", { maximumFractionDigits: 1 })} ${unidad}`;
}

/** Las filas como texto con tabuladores, para pegar en otro programa. */
export function comoTexto(filas: TableRow[]): string {
  return filas.map((f) => `${[f.pattern, ...f.cells].join("\t")}\n`).join("");
}
