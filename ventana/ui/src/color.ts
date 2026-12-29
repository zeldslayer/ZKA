/** Cuentas de color. Sin nada de la ventana: se prueban con `node --test`. */

export function channels(hex: string): [number, number, number] {
  const at = (i: number) => Number.parseInt(hex.slice(i, i + 2), 16);
  return [at(1), at(3), at(5)];
}

function luminance(hex: string): number {
  const [r, g, b] = channels(hex).map((value) => {
    const part = value / 255;
    return part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4;
  }) as [number, number, number];
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** El contraste de WCAG 2, de 1 a 21. */
export function contrast(one: string, other: string): number {
  const [low, high] = [luminance(one), luminance(other)].sort((a, b) => a - b) as [number, number];
  return (high + 0.05) / (low + 0.05);
}

/** La letra, negra o blanca, que más contraste tiene sobre `fill`. */
export function letterOn(fill: string): "#000000" | "#ffffff" {
  return contrast("#000000", fill) >= contrast("#ffffff", fill) ? "#000000" : "#ffffff";
}

/** El color a `heat` (de 0 a 1) de unos pasos repartidos por igual. */
export function along(steps: readonly string[], heat: number): string {
  const at = Math.min(Math.max(heat, 0), 1) * (steps.length - 1);
  const low = Math.floor(at);
  const from = channels(steps[low]!);
  const to = channels(steps[Math.min(low + 1, steps.length - 1)]!);
  const mixed = from.map((value, i) => Math.round(value + (to[i]! - value) * (at - low)));
  return `#${mixed.map((value) => value.toString(16).padStart(2, "0")).join("")}`;
}
