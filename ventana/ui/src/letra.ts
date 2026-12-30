/** La letra de la ventana (Q163). Noto Sans va dentro del programa. */

export const LETRAS = ["noto", "segoe"] as const;
export type Letra = (typeof LETRAS)[number];

export const familias: Record<Letra, string> = {
  noto: '"Noto Sans Variable", "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif',
  segoe: '"Segoe UI Variable Text", "Segoe UI Variable", "Segoe UI", "Noto Sans Variable", system-ui, sans-serif',
};

export function ponLetra(letra: Letra): void {
  document.documentElement.style.setProperty("--letra", familias[letra]);
}

/** Espera a lo de Noto que hace falta para el primer dibujo, para que no parpadee. */
export async function cargaLetra(): Promise<void> {
  const muestra = "AaÑñçÁ0€%";
  const estilos = ["14px", "italic 14px"];
  await Promise.all(estilos.map((estilo) => document.fonts.load(`${estilo} "Noto Sans Variable"`, muestra))).catch(() => {});
}
