import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent, type PointerEvent } from "react";
import type { KeyView, View } from "../api.ts";
import { along, letterOn } from "../color.ts";
import { esquema, type Tema } from "../colores.ts";
import { keyAt, neighbour, type Direccion } from "../geometria.ts";
import { cuerpoDeParte, deMuerta, mapaDeAntes, rayas, renglones } from "../rotulos.ts";
import { nombreDeTecla } from "../nombres.ts";
import type { Textos } from "../textos/es.ts";

export type Colores = "dedo" | "carga" | "esfuerzo";

/** La cifra que la vista escribe y colorea en la tecla: ninguna por dedo. */
const cifraDe = (tecla: KeyView, colores: Colores) => (colores === "carga" ? tecla.load : colores === "esfuerzo" ? tecla.effort : null);

/** Unidades del dibujo por tecla, separación y margen para las etiquetas. */
const U = 60;
const HUECO = 2.5;
const MARGEN = 16;

export const ZOOM_MIN = 0.5;
export const ZOOM_MAX = 4;
export const acota = (zoom: number) => Math.min(Math.max(zoom, ZOOM_MIN), ZOOM_MAX);

const FLECHAS: Record<string, Direccion> = {
  ArrowLeft: "left",
  ArrowRight: "right",
  ArrowUp: "up",
  ArrowDown: "down",
};

function pinta(tecla: KeyView, colores: Colores, tema: Tema): { fondo: string; letra: string } {
  const dedos = esquema.dedos[tema];
  if (colores === "dedo") {
    const suyos = tecla.rests.length ? dedos.dedos : dedos.otras;
    return { fondo: tecla.finger ? suyos[tecla.finger.code] : dedos.sinDedo, letra: dedos.letra };
  }
  const cifra = cifraDe(tecla, colores);
  if (!cifra) return { fondo: dedos.sinDedo, letra: dedos.letra };
  const fondo = along(esquema.carga[tema], cifra.heat);
  return { fondo, letra: letterOn(fondo) };
}

/** Los rectángulos de una tecla, en unidades del dibujo y sin girar. */
function rectangulos(tecla: KeyView): [number, number, number, number][] {
  const left = (tecla.x - tecla.w / 2) * U;
  const top = (tecla.y - tecla.h / 2) * U;
  const uno: [number, number, number, number] = [left, top, tecla.w * U, tecla.h * U];
  if (!tecla.extra) return [uno];
  const [x, y, w, h] = tecla.extra;
  return [uno, [left + x * U, top + y * U, w * U, h * U]];
}

const giro = (tecla: KeyView) => (tecla.angle ? `rotate(${tecla.angle} ${tecla.x * U} ${tecla.y * U})` : undefined);

/** El contorno: cada rectángulo con su borde y, encima, los rellenos, que tapan lo interior. */
function Silueta({ tecla, fondo, clase }: { tecla: KeyView; fondo: string; clase?: string }) {
  const cajas = rectangulos(tecla);
  const rect = ([x, y, w, h]: [number, number, number, number], i: number, clases: string, fill: string) => (
    <rect key={i} className={clases} x={x + HUECO} y={y + HUECO} width={w - 2 * HUECO} height={h - 2 * HUECO} rx={7} fill={fill} />
  );
  return (
    <>
      {cajas.map((caja, i) => rect(caja, i, `borde ${clase ?? ""}`, "none"))}
      {cajas.map((caja, i) => rect(caja, i + 2, "relleno", fondo))}
    </>
  );
}

function Cara({ tecla, colores, tema, textos }: { tecla: KeyView; colores: Colores; tema: Tema; textos: Textos["teclado"] }) {
  const { fondo, letra } = pinta(tecla, colores, tema);
  // El espacio, con su nombre: el signo ␠ no se lee.
  const escrito = tecla.label === "␠" ? textos.espacio : tecla.label;
  const { lineas, cuerpo } = renglones(escrito, tecla.w);
  const x = tecla.x * U;
  const y = tecla.y * U;
  const cifra = cifraDe(tecla, colores);
  // En el mapa de calor, la letra y el porcentaje suben para dejar sitio a la
  // raya: en todas las teclas, repose alguien o no.
  const calor = colores !== "dedo";
  const muerta = tecla.kind === "dead" ? deMuerta(tecla.h, calor) : null;
  return (
    <>
      <Silueta tecla={tecla} fondo={fondo} clase={tecla.finger ? "" : "sin-dedo"} />
      <text
        className={`rotulo ${tecla.kind} ${tecla.implicit ? "implicita" : ""}`}
        x={x}
        y={muerta ? y + muerta.signo : cifra ? y - 8 : y}
        fontSize={muerta ? Math.min(cuerpo, muerta.cuerpo) : cuerpo}
        fill={letra}
      >
        {lineas.length === 1
          ? escrito
          : lineas.map((linea, i) => (
              <tspan key={i} x={x} dy={(i === 0 ? -0.5 : 1) * cuerpo}>
                {linea}
              </tspan>
            ))}
      </text>
      {muerta && (
        <text className="menudo" x={x} y={y + muerta.nombre} fill={letra}>
          {textos.muerta}
        </text>
      )}
      {rayas(tecla, calor).map((raya, i) => (
        <rect key={i} className="reposo" {...raya} rx={1.5} fill={letra} />
      ))}
      {cifra && (
        <text
          className="menudo porcentaje"
          x={x}
          y={y + tecla.h * U * 0.2}
          // Por encima de la hoja de estilos: una cifra nunca se sale de su tecla.
          style={{ fontSize: cuerpoDeParte(cifra.text, tecla.w, tecla.h) }}
          fill={letra}
        >
          {cifra.text}
        </text>
      )}
    </>
  );
}

/** El marco a rayas y las etiquetas de una tecla con un repetido nuevo. */
function Marca({ tecla, textos, escala }: { tecla: KeyView; textos: Textos["teclado"]; escala: number }) {
  // Con el teclado pequeño, las etiquetas no encogen con él.
  const crece = Math.min(Math.max(1 / escala, 1), 1.4);
  const repetido = tecla.repeated!;
  const veces = textos.veces(repetido.places);
  const [x, y, w, h] = rectangulos(tecla)[0]!;
  const ancho = 12 + 8.5 * veces.length;
  return (
    <g transform={giro(tecla)} className="marca" aria-hidden="true">
      {["fondo", "rayas"].map((clase) =>
        rectangulos(tecla).map(([rx, ry, rw, rh], i) => (
          <rect key={`${clase}${i}`} className={clase} x={rx + 2} y={ry + 2} width={rw - 4} height={rh - 4} rx={8} />
        )),
      )}
      <g transform={`translate(${x + w + 4} ${y + 2}) scale(${crece}) translate(${-ancho} ${-11})`}>
        <rect className="etiqueta" width={ancho} height={19} rx={5} />
        <text x={ancho / 2} y={10}>
          {veces}
        </text>
      </g>
      {repetido.in_use && (
        <g transform={`translate(${x + w / 2} ${y + h - 5}) scale(${crece})`}>
          <rect className="etiqueta" x={-25} width={50} height={17} rx={5} />
          <text className="uso" y={9}>
            {textos.enUso}
          </text>
        </g>
      )}
    </g>
  );
}

/** La caja del dibujo de un teclado, con su margen. */
function cajaDe([minX, minY, maxX, maxY]: View["bounds"]) {
  return { x: minX * U - MARGEN, y: minY * U - MARGEN, w: (maxX - minX) * U + 2 * MARGEN, h: (maxY - minY) * U + 2 * MARGEN };
}

/** El mismo dibujo, para verlo sin editarlo: ocupa lo que le den. */
export function Previo(props: { keys: KeyView[]; bounds: View["bounds"]; tema: Tema; textos: Textos["teclado"]; nombre: string }) {
  const caja = cajaDe(props.bounds);
  return (
    <svg className="teclado previo" viewBox={`${caja.x} ${caja.y} ${caja.w} ${caja.h}`} role="img" aria-label={props.nombre}>
      {props.keys.map((tecla) => (
        <g key={tecla.id} data-previo={tecla.id} className="tecla" transform={giro(tecla)}>
          <Cara tecla={tecla} colores="dedo" tema={props.tema} textos={props.textos} />
        </g>
      ))}
    </svg>
  );
}

interface Arrastre {
  origen: string;
  puntero: number;
  x0: number;
  y0: number;
  dx: number;
  dy: number;
  activo: boolean;
  destino: string | null;
}

export function Teclado(props: {
  vista: View;
  colores: Colores;
  tema: Tema;
  textos: Textos["teclado"];
  elegida: string | null;
  /** La tecla que espera pareja tras «Intercambiar con…». */
  pendiente: string | null;
  zoom: number;
  alCambiarZoom: (zoom: number) => void;
  alElegir: (id: string) => void;
  alIntercambiar: (una: string, otra: string) => void;
  alEditar: (id: string) => void;
  alDejar: () => void;
}) {
  const { vista, textos, elegida, pendiente, zoom } = props;
  const marco = useRef<HTMLDivElement>(null);
  const dibujo = useRef<SVGSVGElement>(null);
  const [hueco, setHueco] = useState({ ancho: 0, alto: 0 });
  const [arrastre, setArrastre] = useState<Arrastre | null>(null);
  const fondo = useRef<{ x: number; y: number; izquierda: number; arriba: number } | null>(null);

  const caja = cajaDe(vista.bounds);
  const escala = hueco.ancho > 0 ? Math.min(hueco.ancho / caja.w, hueco.alto / caja.h) * zoom : 0;

  useLayoutEffect(() => {
    const elemento = marco.current!;
    // El tamaño sin contar las barras de desplazamiento, para no oscilar.
    const mide = () => setHueco({ ancho: elemento.offsetWidth - 2, alto: elemento.offsetHeight - 2 });
    mide();
    const observador = new ResizeObserver(mide);
    observador.observe(elemento);
    return () => observador.disconnect();
  }, []);

  // Ctrl + rueda acerca sin mover lo que está bajo el puntero.
  const ancla = useRef<{ x: number; y: number; factor: number } | null>(null);
  useEffect(() => {
    const elemento = marco.current!;
    const rueda = (event: WheelEvent) => {
      if (!event.ctrlKey) return;
      event.preventDefault();
      const nuevo = acota(zoom * (event.deltaY < 0 ? 1.15 : 1 / 1.15));
      const borde = elemento.getBoundingClientRect();
      ancla.current = { x: event.clientX - borde.left, y: event.clientY - borde.top, factor: nuevo / zoom };
      props.alCambiarZoom(nuevo);
    };
    elemento.addEventListener("wheel", rueda, { passive: false });
    return () => elemento.removeEventListener("wheel", rueda);
  }, [zoom]);
  useLayoutEffect(() => {
    const a = ancla.current;
    const elemento = marco.current!;
    if (!a) return;
    ancla.current = null;
    elemento.scrollLeft = (elemento.scrollLeft + a.x) * a.factor - a.x;
    elemento.scrollTop = (elemento.scrollTop + a.y) * a.factor - a.y;
  }, [zoom]);

  const punto = (event: PointerEvent): [number, number] => {
    const borde = dibujo.current!.getBoundingClientRect();
    return [(caja.x + (event.clientX - borde.left) / escala) / U, (caja.y + (event.clientY - borde.top) / escala) / U];
  };

  const enfoca = (id: string) => dibujo.current?.querySelector<SVGGElement>(`[data-tecla="${CSS.escape(id)}"]`)?.focus();

  const elige = (id: string) => {
    if (pendiente && pendiente !== id) props.alIntercambiar(pendiente, id);
    else props.alElegir(id);
  };

  const pulsa = (event: PointerEvent) => {
    if (event.button !== 0 && event.button !== 1) return;
    // El botón central desplaza desde cualquier sitio.
    const id = event.button === 0 ? keyAt(vista.keys, ...punto(event)) : null;
    event.preventDefault();
    dibujo.current!.setPointerCapture(event.pointerId);
    if (id) {
      // El foco sale del campo que se estuviera editando, que así se aplica.
      enfoca(id);
      setArrastre({ origen: id, puntero: event.pointerId, x0: event.clientX, y0: event.clientY, dx: 0, dy: 0, activo: false, destino: null });
    } else {
      const m = marco.current!;
      fondo.current = { x: event.clientX, y: event.clientY, izquierda: m.scrollLeft, arriba: m.scrollTop };
    }
  };

  const mueve = (event: PointerEvent) => {
    if (fondo.current) {
      const { x, y, izquierda, arriba } = fondo.current;
      marco.current!.scrollLeft = izquierda - (event.clientX - x);
      marco.current!.scrollTop = arriba - (event.clientY - y);
    }
    if (!arrastre) return;
    const dx = event.clientX - arrastre.x0;
    const dy = event.clientY - arrastre.y0;
    const activo = arrastre.activo || Math.hypot(dx, dy) > 5;
    const bajo = activo ? keyAt(vista.keys, ...punto(event)) : null;
    setArrastre({ ...arrastre, dx, dy, activo, destino: bajo === arrastre.origen ? null : bajo });
  };

  const suelta = () => {
    fondo.current = null;
    if (!arrastre) return;
    setArrastre(null);
    if (!arrastre.activo) elige(arrastre.origen);
    else if (arrastre.destino) {
      props.alIntercambiar(arrastre.origen, arrastre.destino);
      enfoca(arrastre.destino);
    }
  };

  const cancela = () => {
    fondo.current = null;
    setArrastre(null);
  };

  useEffect(() => {
    if (!arrastre) return;
    const escape = (event: globalThis.KeyboardEvent) => {
      if (event.key === "Escape") {
        event.stopPropagation();
        cancela();
      }
    };
    window.addEventListener("keydown", escape, true);
    return () => window.removeEventListener("keydown", escape, true);
  }, [arrastre !== null]);

  const conFoco = vista.keys.some((tecla) => tecla.id === elegida) ? elegida : vista.keys[0]?.id;

  const teclea = (event: KeyboardEvent, id: string) => {
    const direccion = FLECHAS[event.key];
    if (direccion && !event.ctrlKey && !event.altKey) {
      event.preventDefault();
      const otra = neighbour(vista.keys, id, direccion);
      enfoca(otra);
      props.alElegir(otra);
    } else if (event.key === "Enter") {
      event.preventDefault();
      if (pendiente && pendiente !== id) props.alIntercambiar(pendiente, id);
      else props.alEditar(id);
    } else if (event.key === " ") {
      event.preventDefault();
      elige(id);
    } else if (event.key === "Escape") {
      props.alDejar();
    }
  };

  const agarrada = arrastre?.activo ? vista.keys.find((tecla) => tecla.id === arrastre.origen) : undefined;
  const resaltada = (id: string | null) => vista.keys.find((tecla) => tecla.id === id);

  return (
    <div className="marco" ref={marco}>
      <svg
        ref={dibujo}
        className={`teclado ${arrastre?.activo ? "arrastrando" : ""} ${pendiente ? "esperando" : ""} ${mapaDeAntes(props.colores, vista.load_current) ? "mapa-antes" : ""}`}
        width={caja.w * escala}
        height={caja.h * escala}
        viewBox={`${caja.x} ${caja.y} ${caja.w} ${caja.h}`}
        role="group"
        aria-label={textos.nombre(vista.name)}
        onPointerDown={pulsa}
        onPointerMove={mueve}
        onPointerUp={suelta}
        onPointerCancel={cancela}
      >
        {vista.keys.map((tecla) => (
          <g
            key={tecla.id}
            data-tecla={tecla.id}
            className={`tecla ${agarrada?.id === tecla.id ? "origen" : ""}`}
            transform={giro(tecla)}
            role="button"
            tabIndex={tecla.id === conFoco ? 0 : -1}
            aria-pressed={tecla.id === elegida}
            aria-label={nombreDeTecla(tecla, textos, vista.visible_note !== null, props.colores)}
            onKeyDown={(event) => teclea(event, tecla.id)}
          >
            <Cara tecla={tecla} colores={props.colores} tema={props.tema} textos={textos} />
          </g>
        ))}
        {[
          { tecla: resaltada(elegida), clase: "seleccion" },
          { tecla: resaltada(arrastre?.destino ?? null), clase: "destino" },
        ].map(
          ({ tecla, clase }) =>
            tecla && (
              <g key={clase} className={clase} transform={giro(tecla)} aria-hidden="true">
                {rectangulos(tecla).map(([x, y, w, h], i) => (
                  <rect key={i} x={x + 1} y={y + 1} width={w - 2} height={h - 2} rx={9} />
                ))}
              </g>
            ),
        )}
        {vista.keys.map((tecla) => tecla.repeated?.new && <Marca key={tecla.id} tecla={tecla} textos={textos} escala={escala || 1} />)}
        {agarrada && (
          <g className="copia" transform={`translate(${arrastre!.dx / escala} ${arrastre!.dy / escala})`} aria-hidden="true">
            <g transform={giro(agarrada)}>
              <Cara tecla={agarrada} colores={props.colores} tema={props.tema} textos={textos} />
            </g>
          </g>
        )}
      </svg>
    </div>
  );
}
