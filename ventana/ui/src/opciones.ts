/**
 * Las opciones del análisis. Salen de una sola lista de datos, la de
 * `textos.opciones.categorias`: añadir una opción es añadir allí una entrada.
 */
import type { Options } from "./api.ts";

/** El perfil de esfuerzo de fábrica. */
export const PERFIL_DE_FABRICA = "balanced";

export interface Opcion {
  id: keyof Options;
  nombre: string;
  /** Qué cambia en las cifras y cuándo conviene. */
  explica: string;
  fabrica: string | number | boolean;
  valores: readonly (readonly [string | number | boolean, string])[];
  /** Solo se puede elegir con un teclado que tenga teclas numéricas. */
  numerico?: boolean;
}

export interface Categoria {
  id: string;
  nombre: string;
  opciones: readonly Opcion[];
}

export const opcionesDe = (categorias: readonly Categoria[]): Opcion[] => categorias.flatMap((c) => c.opciones);

export function deFabrica(categorias: readonly Categoria[]): Options {
  return Object.fromEntries(opcionesDe(categorias).map((o) => [o.id, o.fabrica])) as unknown as Options;
}

export const apagada = (opcion: Opcion, hayNumerico: boolean): boolean => opcion.numerico === true && !hayNumerico;

/** Lo que se marca: en una apagada, lo de fábrica, que es lo que se hace. */
export function valorALaVista(opciones: Options, opcion: Opcion, hayNumerico: boolean): string | number | boolean {
  return apagada(opcion, hayNumerico) ? opcion.fabrica : opciones[opcion.id];
}

/** Las que no están como de fábrica. */
export function cambiadas(opciones: Options, categorias: readonly Categoria[], hayNumerico: boolean): (keyof Options)[] {
  return opcionesDe(categorias)
    .filter((o) => valorALaVista(opciones, o, hayNumerico) !== o.fabrica)
    .map((o) => o.id);
}
