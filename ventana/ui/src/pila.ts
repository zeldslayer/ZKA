/** Los diálogos a la vista, de abajo arriba, que solo cierra el programa. */

export interface Caja {
  readonly open: boolean;
  showModal(): void;
  close(): void;
}

/** Abre lo que se haya cerrado sin pedirlo, sin cambiar cuál va encima. */
export function repon(pila: readonly Caja[]): void {
  const primero = pila.findIndex((caja) => !caja.open);
  if (primero < 0) return;
  const desde = pila.slice(primero);
  desde.filter((caja) => caja.open).forEach((caja) => caja.close());
  desde.forEach((caja) => caja.showModal());
}
