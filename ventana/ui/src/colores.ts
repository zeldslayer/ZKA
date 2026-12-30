/**
 * Todos los colores de la ventana, con nombre de esquema y en claro y oscuro.
 * Para ofrecer otro esquema se añade aquí.
 */

export type Tema = "claro" | "oscuro";
export type Dedo = "LP" | "LR" | "LM" | "LI" | "LT" | "RT" | "RI" | "RM" | "RR" | "RP";

export interface ColoresDedos {
  letra: string;
  sinDedo: string;
  /** Las teclas en que reposa un dedo, y las barras de carga por dedo. */
  dedos: Record<Dedo, string>;
  /** Las demás teclas de cada dedo (Q162). */
  otras: Record<Dedo, string>;
}

/** Los de un meñique, anular, medio, índices y pulgares en su sitio. */
function porDedo(
  menique: string,
  anular: string,
  medio: string,
  indiceIzquierdo: string,
  indiceDerecho: string,
  pulgar: string,
): Record<Dedo, string> {
  return {
    LP: menique, LR: anular, LM: medio, LI: indiceIzquierdo, LT: pulgar,
    RT: pulgar, RI: indiceDerecho, RM: medio, RR: anular, RP: menique,
  };
}

/** Los elegidos (Q129). */
export const esquema = {
  dedos: {
    nombre: "Pastel",
    claro: {
      letra: "#16181d",
      sinDedo: "#f1f2f4",
      dedos: porDedo("#f8a49d", "#f1c781", "#c7f0ac", "#79daf7", "#caf1fe", "#bdbdc5"),
      otras: porDedo("#ec9993", "#e5bc76", "#bce4a1", "#6dcfeb", "#bfe6f2", "#b2b2ba"),
    } satisfies ColoresDedos,
    oscuro: {
      letra: "#ffffff",
      sinDedo: "#2a2d35",
      dedos: porDedo("#8a5167", "#655333", "#56753d", "#21527e", "#486e92", "#3d3c43"),
      otras: porDedo("#7f485d", "#5b492a", "#4c6b33", "#164974", "#3f6488", "#34343a"),
    } satisfies ColoresDedos,
  },
  carga: {
    nombre: "Azul",
    claro: ["#f2f7fd", "#d9ebfe", "#bfdefe", "#a6d0fd", "#8cc3fc", "#6ba8eb", "#4b8dda", "#2c71c9", "#0555b7"],
    oscuro: ["#22262c", "#20344b", "#214166", "#234e81", "#245b9b", "#266ab6", "#2979d1", "#2b87ec", "#3d98fe"],
  },
};

/** Los de la ventana. `repetido` es la franja y las etiquetas de lo repetido. */
export const temas = {
  claro: {
    fondo: "#eef0f3",
    superficie: "#ffffff",
    texto: "#16181d",
    suave: "#4d535e",
    linea: "#cfd3da",
    borde: "#8a909c",
    acento: "#0555b7",
    sobreAcento: "#ffffff",
    aviso: "#5c2e00",
    avisoFondo: "#ffe9c7",
    error: "#a3122a",
    repetido: "#16181d",
    sobreRepetido: "#ffc44d",
  },
  oscuro: {
    fondo: "#121418",
    superficie: "#1b1e24",
    texto: "#eceef2",
    suave: "#aab1bd",
    linea: "#333843",
    borde: "#6d7482",
    acento: "#95d3ff",
    sobreAcento: "#08131f",
    aviso: "#ffdca6",
    avisoFondo: "#3b2a10",
    error: "#ffa0ac",
    repetido: "#ffc44d",
    sobreRepetido: "#16181d",
  },
} satisfies Record<Tema, Record<string, string>>;
