/** Lo que la interfaz dice o atenúa según en qué esté el teclado. */
import type { Colores } from "./componentes/Teclado.tsx";
import type { Textos } from "./textos/es.ts";

/** Sin archivo, lo «guardado» es lo que se abrió. */
export function columnaDeDiferencia(archivo: string | null, textos: Textos): string {
  return archivo === null ? textos.metricas.diferenciaAlAbrir : textos.metricas.diferencia;
}

export function mapaDeAntes(colores: Colores, vigente: boolean): boolean {
  return colores === "carga" && !vigente;
}
