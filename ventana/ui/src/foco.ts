/**
 * El foco al cambiar de pestaña. El panel que se deja no se quita, solo se
 * oculta: sin esto el foco, y lo que se teclee, se quedan en él.
 */
interface Enfocable {
  focus(): void;
}
interface Panel {
  contains(elemento: never): boolean;
}

export function focoDePestanas() {
  /** Lo último que tuvo el foco en «Estadística» fue la tabla. */
  let enTabla = false;
  return {
    /** Algo de «Estadística» recibe el foco. */
    entra(elemento: unknown, tabla: unknown) {
      enTabla = elemento === tabla;
    },
    /** Antes de ocultar el panel: el foco pasa a la pestaña, y lo escrito se resuelve como al perderlo. */
    antes(activo: unknown, saliente: Panel | null, pestana: Enfocable | null) {
      if (activo && saliente?.contains(activo as never)) pestana?.focus();
    },
    /** Ya a la vista. */
    despues(hacia: "teclado" | "estadistica", tabla: Enfocable | null) {
      if (hacia === "estadistica" && enTabla) tabla?.focus();
    },
  };
}
