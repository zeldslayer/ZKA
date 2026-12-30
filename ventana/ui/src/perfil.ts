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
