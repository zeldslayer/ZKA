/** Lo que la interfaz dice o atenúa según en qué esté el teclado. */
import type { KeyView, LevelDetail, TableRow, View, LoadScope } from "./api.ts";
import type { Dedo } from "./colores.ts";
import type { Colores } from "./componentes/Teclado.tsx";
import type { Textos } from "./textos/es.ts";

/** Sin archivo, lo «guardado» es lo que se abrió. */
export function columnaDeDiferencia(archivo: string | null, textos: Textos): string {
  return archivo === null ? textos.metricas.diferenciaAlAbrir : textos.metricas.diferencia;
}

export function mapaDeAntes(colores: Colores, vigente: boolean): boolean {
  return colores === "carga" && !vigente;
}

/** Qué dice una diferencia ya escrita: el cero justo es «sin cambio». */
export function claseDeDiferencia(delta: string | null): "igual" | "distinta" | "no-comparable" {
  if (delta === null) return "no-comparable";
  return delta === "0 pp" || delta === "0 u" || delta === "0" ? "igual" : "distinta";
}

/**
 * La diferencia como se ve, en una línea: «menos de +0,01» es «+<0,01», y
 * `leida` es entonces lo que se dice en voz alta.
 */
export function diferenciaEscrita(delta: string): { escrita: string; leida: string | null } {
  const menos = /^menos de ([+−])(.*)$/.exec(delta);
  return menos ? { escrita: `${menos[1]}<${menos[2]}`, leida: delta } : { escrita: delta, leida: null };
}

/**
 * Lo leído y el total, en la unidad del total y siempre con un decimal: así el
 * texto no cambia de largo a cada paso.
 */
export function avanceEscrito(leido: number, total: number): { leido: string; total: string } {
  const [parte, unidad] = total >= 1e6 ? [1e6, "MB"] : [1e3, "kB"];
  const cifra = (n: number) =>
    `${(n / parte).toLocaleString("es-ES", { minimumFractionDigits: 1, maximumFractionDigits: 1 })} ${unidad}`;
  return { leido: cifra(leido), total: cifra(total) };
}

/**
 * Las casillas de reposo de una tecla: la de su dedo o, si la comparten los
 * pulgares, una por cada uno. La marcada queda fija, que un reposo solo se
 * mueve; sin dedo, una apagada.
 */
export function casillasDeReposo(dedo: Dedo | null, compartida: boolean, reposan: readonly string[]): { de: Dedo | null; reposa: boolean; fija: boolean; apagada: boolean }[] {
  const de: (Dedo | null)[] = compartida ? ["LT", "RT"] : [dedo];
  return de.map((uno) => {
    const reposa = uno !== null && reposan.includes(uno);
    return { de: uno, reposa, fija: reposa, apagada: uno === null };
  });
}

/** El valor de la lista «Dedo» que no es un dedo: la pulsan los dos pulgares. */
const AMBOS = "ambos";

/** Las opciones de la lista «Dedo»: los diez y, tras el pulgar derecho, los dos pulgares. */
export function opcionesDeDedo(dedos: readonly { code: Dedo; name: string }[], losDos: string): { value: string; name: string }[] {
  return dedos.flatMap(({ code, name }) => [{ value: code, name }, ...(code === "RT" ? [{ value: AMBOS, name: losDos }] : [])]);
}

/** Lo que la lista marca de una tecla. */
export function dedoEnLaLista(dedo: Dedo | null, compartida: boolean): string {
  return compartida ? AMBOS : (dedo ?? "");
}

/**
 * Lo que se pide al elegir en la lista. Con los dos, se guarda el pulgar que ya
 * tenía, que cuál sea no importa; un dedo solo deja de compartirla.
 */
export function dedoElegido(valor: string, actual: Dedo | null): { finger: Dedo | null; shared: boolean } {
  if (valor !== AMBOS) return { finger: (valor || null) as Dedo | null, shared: false };
  return { finger: actual === "RT" ? "RT" : "LT", shared: true };
}

/** Las filas como texto con tabuladores, para pegar en otro programa. */
export function comoTexto(filas: TableRow[]): string {
  return filas.map((f) => `${[f.pattern, ...f.cells].join("\t")}\n`).join("");
}

/**
 * La letra del porcentaje de una tecla de `w` por `h`: la de siempre o, si no
 * cabe entero, la que haga falta. Los avances son los de una letra ancha.
 */
export function cuerpoDeParte(texto: string, w: number, h: number): number {
  const avance = (c: string) => ({ ",": 0.32, ".": 0.32, " ": 0.32, "\u00a0": 0.32, "%": 0.96, "<": 0.84 })[c] ?? 0.64;
  const em = [...texto].reduce((suma, c) => suma + avance(c), 0);
  return Math.min(10, (w * 60 - 6) / em, h * 60 * 0.2);
}

/** Por qué no hay escala de carga, pidiendo solo lo que falta. */
export function sinCarga(hayProyecto: boolean, hayTexto: boolean, textos: Textos["leyenda"]): string {
  if (!hayProyecto) return textos.sinCifras;
  return hayTexto ? textos.sinCifrasAun : textos.sinTexto;
}

/**
 * El rótulo de una tecla de `w` de ancho: su cuerpo y, si son dos palabras que
 * en una línea quedarían pequeñas, los dos renglones.
 */
export function renglones(texto: string, w: number): { lineas: string[]; cuerpo: number } {
  const largo = (linea: string) => [...linea].length;
  const cabe = (lineas: string[]) => {
    // F1 a F12 van juntas: todas con la letra de la más larga.
    const mayor = Math.max(...lineas.map(largo), /^F\d+$/.test(texto) ? 3 : 1);
    return Math.max(8, Math.min(mayor <= 2 && lineas.length === 1 ? 23 : 15, (w * 60 - 12) / (0.6 * mayor)));
  };
  const una = cabe([texto]);
  const palabras = texto.split(" ");
  if (una >= 13 || palabras.length !== 2) return { lineas: [texto], cuerpo: una };
  return { lineas: palabras, cuerpo: cabe(palabras) };
}

/** El título de la escala de carga. Con solo lo que se ve, lo que dice Rust. */
export function tituloDeCarga(vista: Pick<View, "visible_note">, textos: Textos): string {
  return vista.visible_note ?? textos.leyenda.carga;
}

/**
 * Las rayas de reposo, en unidades del dibujo (60 por tecla): una por dedo, bajo
 * la letra; con dos, una a cada lado del centro. En el mapa de calor son más
 * finas y van más abajo, bajo el porcentaje.
 */
export function rayas(tecla: Pick<KeyView, "x" | "y" | "h" | "rests">, carga: boolean) {
  const [height, sube] = carga ? [3, 10] : [4, 13];
  const width = 20;
  const paso = width + 4;
  const cuantas = tecla.rests.length;
  const primera = tecla.x * 60 - (width + paso * (cuantas - 1)) / 2;
  const y = (tecla.y + tecla.h / 2) * 60 - sube;
  return tecla.rests.map((_, i) => ({ x: primera + paso * i, y, width, height }));
}

/** El alcance que se pide: «solo lo que se ve» es cosa del mapa de calor. */
export function alcancePedido(colores: Colores, alcance: LoadScope): LoadScope {
  return colores === "carga" ? alcance : "all";
}

/**
 * Dónde van «muerta» y su signo, desde el centro de una tecla de `h` de alto. En
 * el mapa de calor, con el porcentaje debajo, el signo es más pequeño para que
 * ninguno de los trece toque lo de arriba ni lo de abajo.
 */
export function deMuerta(h: number, carga: boolean): { nombre: number; signo: number; cuerpo: number } {
  return carga ? { nombre: -h * 60 * 0.35, signo: -5.5, cuerpo: 18 } : { nombre: -h * 60 * 0.31, signo: 4, cuerpo: 23 };
}

/** Lo que el panel dice de un nivel que no tiene nada escrito a medias. */
export function notaDeNivel(detalle: Pick<LevelDetail, "kind" | "origin" | "value">, textos: Textos["panel"]): string | null {
  if (detalle.origin === "implicit") return textos.implicita;
  if (detalle.origin === "silenced") return textos.anulada;
  if (detalle.kind === "label") return textos.rotulo;
  return detalle.kind === "text" && detalle.value === " " ? textos.espacio : null;
}

/** Las opciones de «LSB desde»: lo que se envía, en centésimas de u, y su nombre. */
export function umbralesDeLsb(): { valor: number; nombre: string }[] {
  return Array.from({ length: 12 }, (_, i) => {
    const valor = 25 * (i + 1);
    return { valor, nombre: `${(valor / 100).toLocaleString("es-ES")} u` };
  });
}
