/** Lo escrito en la ventana de un perfil de esfuerzo, sin calcular nada. */
import type { Draft } from "./api.ts";

export const DEDOS = ["LP", "LR", "LM", "LI", "LT", "RT", "RI", "RM", "RR", "RP"] as const;

/** La casilla del mismo dedo en la otra mano; `null` si no es de un dedo. */
export function pareja(clave: string): string | null {
  const [, antes, mano, dedo] = /^(target\.)?([LR])([PRMIT])$/.exec(clave) ?? [];
  return mano ? `${antes ?? ""}${mano === "L" ? "R" : "L"}${dedo}` : null;
}

/** Las dos manos llevan los mismos valores. */
export function iguales(valores: Draft["values"]): boolean {
  return Object.keys(valores).every((clave) => {
    const otra = pareja(clave);
    return otra === null || valores[otra] === valores[clave];
  });
}

export function pon(borrador: Draft, clave: string, valor: string, espejo: boolean): Draft {
  const otra = espejo ? pareja(clave) : null;
  return { ...borrador, values: { ...borrador.values, [clave]: valor, ...(otra && { [otra]: valor }) } };
}

/** La mano derecha con los valores de la izquierda. */
export function igualadas(borrador: Draft): Draft {
  return Object.keys(borrador.values)
    .filter((clave) => /^(target\.)?L/.test(clave) && pareja(clave) !== null)
    .reduce((antes, clave) => pon(antes, clave, antes.values[clave]!, true), borrador);
}

export function cambiado(guardado: Draft, escrito: Draft): boolean {
  const claves = new Set([...Object.keys(guardado.values), ...Object.keys(escrito.values)]);
  return guardado.formula !== escrito.formula || [...claves].some((c) => guardado.values[c] !== escrito.values[c]);
}

export function conObjetivo(borrador: Draft): Draft {
  const objetivo = Object.fromEntries(DEDOS.map((dedo) => [`target.${dedo}`, "10"]));
  return { ...borrador, values: { ...borrador.values, ...objetivo } };
}

export function sinObjetivo(borrador: Draft): Draft {
  const resto = Object.entries(borrador.values).filter(([clave]) => !clave.startsWith("target."));
  return { ...borrador, values: Object.fromEntries(resto) };
}

/**
 * Guarda sin pisar lo que cambió por fuera desde que se abrió la ficha: en ese
 * caso pregunta. `true` si queda guardado.
 */
export async function guardaSinPisar(pasos: {
  guarda: (pisando: boolean) => Promise<unknown>;
  pregunta: (mensaje: string) => Promise<string | null>;
  recarga: () => Promise<unknown>;
}): Promise<boolean> {
  try {
    await pasos.guarda(false);
    return true;
  } catch (error) {
    const { kind, message } = error as { kind?: string; message?: string };
    if (kind !== "changed") throw error;
    const respuesta = await pasos.pregunta(message ?? "");
    if (respuesta === "pisar") {
      await pasos.guarda(true);
      return true;
    }
    if (respuesta === "recargar") await pasos.recarga();
    return false;
  }
}

/** `borrador` con la carga objetivo de `visto`, la tenga o no. */
export function conElObjetivoDe(borrador: Draft, visto: Draft): Draft {
  const objetivo = Object.entries(visto.values).filter(([clave]) => clave.startsWith("target."));
  const resto = sinObjetivo(borrador);
  return { ...resto, values: { ...resto.values, ...Object.fromEntries(objetivo) } };
}

/** Los pesos de un perfil propio se editan si no se está escribiendo un nombre. */
export function editable(deFabrica: boolean, nombrando: boolean): boolean {
  return !deFabrica && !nombrando;
}

export function focoTras(orden: "copiar" | "renombrar" | "usar" | "guardar" | "borrar"): "titulo" | "cerrar" | "indice" {
  if (orden === "borrar") return "indice";
  return orden === "usar" || orden === "guardar" ? "cerrar" : "titulo";
}
