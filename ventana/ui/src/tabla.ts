/** Lo que se pide al explorador y cómo se ordena desde las cabeceras. */
import type { Column, TableRequest, Target } from "./api.ts";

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

/** La comparación se mantiene mientras ese texto esté y no sea el elegido arriba. */
export function comparable(pedido: TableRequest, textos: Target[], elegido: Target | null): TableRequest {
  const { compare } = pedido;
  if (!compare) return pedido;
  const es = (x: Target | null) => x?.kind === compare.kind && x.name === compare.name && x.version === compare.version;
  return textos.some(es) && !es(elegido) ? pedido : { ...pedido, compare: null };
}
