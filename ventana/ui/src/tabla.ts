/** Lo que se pide al explorador y cómo se ordena desde las cabeceras. */
import type { Column, TableRequest } from "./api.ts";

export const pedidoInicial: TableRequest = {
  family: "n1",
  compare: null,
  search: "",
  invisible: false,
  column: "share",
  ascending: false,
  decimals: 2,
};

/** Cómo está ordenada la tabla que se ve. */
export interface Orden {
  sorted: Column;
  ascending: boolean;
}

export function ordena(pedido: TableRequest, orden: Orden, column: Column): TableRequest {
  const ascending = column === "pattern" || (column === orden.sorted && !orden.ascending);
  return { ...pedido, column, ascending };
}

export function ariaDe(orden: Orden, column: Column): "ascending" | "descending" | "none" {
  if (column !== orden.sorted) return "none";
  return column === "pattern" || orden.ascending ? "ascending" : "descending";
}
