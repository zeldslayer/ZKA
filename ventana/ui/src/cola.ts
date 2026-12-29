/**
 * La cola única de órdenes (encargo U13-A2, punto 1): la siguiente sale cuando la
 * anterior ha contestado, bien o mal. Sin esto, dos órdenes seguidas llegan a
 * Rust en cualquier orden.
 */
export function cola() {
  let ultima: Promise<unknown> = Promise.resolve();
  return <T>(orden: () => Promise<T>): Promise<T> => {
    const esta = ultima.then(orden);
    ultima = esta.catch(() => undefined);
    return esta;
  };
}
