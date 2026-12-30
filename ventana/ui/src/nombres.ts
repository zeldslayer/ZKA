/** Cómo lee un lector de pantalla cada tecla. */

import type { KeyView } from "./api.ts";
import type { Textos } from "./textos/es.ts";

type Nombrable = Pick<KeyView, "id" | "label" | "kind" | "implicit" | "repeated" | "shared_thumb"> & {
  rests: readonly string[];
  finger: { name: string } | null;
  load: { text: string } | null;
  effort?: { text: string } | null;
};

/** `enNivel`: la carga es solo la del nivel a la vista. */
export function nombreDeTecla(tecla: Nombrable, textos: Textos["teclado"], enNivel = false, colores = "dedo"): string {
  const rotulo =
    tecla.kind === "empty"
      ? textos.vacia
      : tecla.label === "␠"
        ? textos.espacio
        : tecla.kind === "dead"
          ? `${tecla.label} ${textos.muerta}`
          : tecla.label;
  // El dedo llega como «Meñique izquierdo (LP)».
  const suyo = tecla.finger?.name.replace(/ \(..\)$/, "").toLowerCase() ?? textos.sinDedo;
  const dedo = tecla.shared_thumb ? textos.dosPulgares : suyo;
  return [
    textos.tecla(tecla.id),
    rotulo,
    tecla.implicit ? textos.mayusculaImplicita : null,
    dedo,
    tecla.rests.length ? textos.reposo : null,
    colores === "esfuerzo"
      ? tecla.effort
        ? textos.esfuerzo(tecla.effort.text)
        : textos.sinEsfuerzo
      : tecla.load
        ? textos.carga(tecla.load.text) + (enNivel ? `, ${textos.enEsteNivel}` : "")
        : null,
    tecla.repeated?.new ? textos.repetida(tecla.repeated.places) : null,
    tecla.repeated?.new && tecla.repeated.in_use ? textos.enUso : null,
  ]
    .filter(Boolean)
    .join(", ");
}
