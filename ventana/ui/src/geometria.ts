/** Geometría de las teclas, en teclas (u). `x` e `y` son el centro. */

export interface Forma {
  id: string;
  x: number;
  y: number;
  w: number;
  h: number;
  /** En grados, en el sentido del reloj, sobre el centro. */
  angle: number;
  /** `[x, y, ancho, alto]` desde la esquina superior izquierda del primero. */
  extra: readonly number[] | null;
}

function inside(key: Forma, x: number, y: number): boolean {
  // El punto se gira al revés que la tecla y se compara sin giro.
  const turn = (-key.angle * Math.PI) / 180;
  const dx = x - key.x;
  const dy = y - key.y;
  const px = dx * Math.cos(turn) - dy * Math.sin(turn) + key.w / 2;
  const py = dx * Math.sin(turn) + dy * Math.cos(turn) + key.h / 2;
  const boxes = [[0, 0, key.w, key.h], ...(key.extra ? [key.extra] : [])];
  return boxes.some((box) => {
    const [left, top, width, height] = box as [number, number, number, number];
    return px >= left && px <= left + width && py >= top && py <= top + height;
  });
}

/** La tecla que hay en un punto; si se solapan, la dibujada encima. */
export function keyAt(keys: readonly Forma[], x: number, y: number): string | null {
  return keys.findLast((key) => inside(key, x, y))?.id ?? null;
}

export type Direccion = "left" | "right" | "up" | "down";

/** La tecla a la que lleva una flecha; la misma si no hay más en ese lado. */
export function neighbour(keys: readonly Forma[], from: string, direction: Direccion): string {
  const start = keys.find((key) => key.id === from);
  if (!start) return from;
  const horizontal = direction === "left" || direction === "right";
  const sign = direction === "left" || direction === "up" ? -1 : 1;
  let best = from;
  let cost = Infinity;
  for (const key of keys) {
    const along = sign * (horizontal ? key.x - start.x : key.y - start.y);
    const aside = Math.abs(horizontal ? key.y - start.y : key.x - start.x);
    // Lo que está en la misma fila o columna gana a lo que está al bies.
    if (along > 0.3 && along + 3 * aside < cost) {
      best = key.id;
      cost = along + 3 * aside;
    }
  }
  return best;
}
