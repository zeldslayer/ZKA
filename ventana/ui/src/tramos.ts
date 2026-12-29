/**
 * Las filas de la tabla, pedidas por tramos. Cada tramo es de una revisión del
 * resultado: el que llega de otra no se guarda, así que nunca se mezclan.
 */

export interface Respuesta<F> {
  revision: number;
  filas: F[];
}

export interface Salidas<F> {
  tamano: number;
  pide: (desde: number, hasta: number) => Promise<Respuesta<F>>;
  /** Han llegado filas. */
  llega: () => void;
}

export function tramos<F>(salidas: Salidas<F>) {
  const { tamano } = salidas;
  let revision = 0;
  let total = 0;
  const guardados = new Map<number, F[]>();
  let pidiendo = false;
  let querido: [number, number] = [0, 0];

  async function sigue() {
    if (pidiendo) return;
    const [desde, hasta] = querido;
    for (let n = Math.floor(desde / tamano); n * tamano < Math.min(hasta, total); n++) {
      if (guardados.has(n)) continue;
      pidiendo = true;
      const pedida = revision;
      let respuesta: Respuesta<F>;
      try {
        respuesta = await salidas.pide(n * tamano, Math.min((n + 1) * tamano, total));
      } catch {
        // Ya lo dirá quien pida la tabla; aquí, poder volver a pedir.
        return;
      } finally {
        pidiendo = false;
      }
      if (respuesta.revision !== revision) {
        // De otra: se vuelve a pedir si mientras ha cambiado la nuestra.
        return void (pedida === revision || sigue());
      }
      guardados.set(n, respuesta.filas);
      salidas.llega();
      return void sigue();
    }
  }

  return {
    /** El resultado que hay ahora. */
    de(nueva: number, cuantas: number) {
      if (nueva !== revision) guardados.clear();
      revision = nueva;
      total = cuantas;
    },
    fila: (i: number): F | null => guardados.get(Math.floor(i / tamano))?.[i % tamano] ?? null,
    /** Las filas de esos tramos (sin el último número), o `null` si el resultado cambia. */
    async todas(rangos: [number, number][]): Promise<F[] | null> {
      const de = revision;
      const filas: F[] = [];
      for (const [desde, hasta] of rangos) {
        for (let i = desde; i < hasta; ) {
          const n = Math.floor(i / tamano);
          const respuesta = await salidas.pide(n * tamano, Math.min((n + 1) * tamano, total));
          if (respuesta.revision !== de || revision !== de) return null;
          const fin = Math.min(hasta, (n + 1) * tamano);
          filas.push(...respuesta.filas.slice(i - n * tamano, fin - n * tamano));
          i = fin;
        }
      }
      return filas;
    },
    quiere(desde: number, hasta: number) {
      querido = [desde, hasta];
      void sigue();
    },
  };
}
