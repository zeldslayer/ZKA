// Lo que llega de Rust (`comun`). Aquí no se calcula ninguna cifra.
export type Cifra = { valor: number; texto: string; diferencia: number | null; diferencia_texto: string | null };
export type Resultados = {
  sfb: Cifra | null;
  alternancia: Cifra | null;
  cobertura: Cifra | null;
  dedos: { dedo: string; nombre: string; cifra: Cifra | null }[];
  milisegundos: number;
};
export type Tecla = {
  id: string; x: number; y: number; w: number; h: number; extra: [number, number, number, number] | null;
  giro: number; grupo: number; texto: string | null; clase: "letra" | "muerta" | "funcion" | "rotulo" | null;
  dedo: string | null; carga_texto: string | null; intensidad: number;
};
export type Vista = {
  teclado: "iso" | "ergodox"; capa: "base" | "numeros"; nivel: "normal" | "shift" | "altgr" | "shiftaltgr";
  teclas: Tecla[]; grupos: { pivote: [number, number]; angulo: number }[];
  limites: [number, number, number, number]; puede_deshacer: boolean; puede_rehacer: boolean;
};
export type Pantalla = { vista: Vista; resultados: Resultados };
export type Orden =
  | { que: "ver" | "deshacer" | "rehacer" | "reiniciar" }
  | { que: "teclado"; teclado: Vista["teclado"] }
  | { que: "capa"; capa: Vista["capa"] }
  | { que: "nivel"; nivel: Vista["nivel"] }
  | { que: "cambiar"; a: string; b: string };
export type Pie = { milisegundos: number; megas: number; motor: string; ruta: string };
