import { useEffect, useRef, useState } from "react";
import type { Tecla, Vista } from "./tipos";

type Punto = { x: number; y: number };
type Gesto =
  | { que: "tecla"; puntero: number; id: string; desde: Punto; arrastrando: boolean }
  | { que: "fondo"; puntero: number; desde: Punto };

const MARGEN = 0.15;
export const ZOOM = { minimo: 0.5, maximo: 3 };
const acotar = (zoom: number) => Math.min(ZOOM.maximo, Math.max(ZOOM.minimo, zoom));

type Props = {
  vista: Vista;
  colores: "dedo" | "carga";
  zoom: number;
  ponerZoom: (zoom: number) => void;
  intercambiar: (a: string, b: string) => void;
};

export function Teclado({ vista, colores, zoom, ponerZoom, intercambiar }: Props) {
  const svg = useRef<SVGSVGElement>(null);
  const gesto = useRef<Gesto | null>(null);
  const [desplazado, desplazar] = useState<Punto>({ x: 0, y: 0 });
  const [elegida, elegir] = useState<string | null>(null);
  const [arrastre, arrastrar] = useState<{ de: string; sobre: string | null; en: Punto } | null>(null);

  const [x0, y0, x1, y1] = vista.limites;
  const ancho = (x1 - x0 + 2 * MARGEN) / zoom;
  const alto = (y1 - y0 + 2 * MARGEN) / zoom;
  const caja = `${(x0 + x1) / 2 - ancho / 2 + desplazado.x} ${(y0 + y1) / 2 - alto / 2 + desplazado.y} ${ancho} ${alto}`;

  /** Un punto de la pantalla en unidades del dibujo. */
  const enDibujo = (p: Punto) => new DOMPoint(p.x, p.y).matrixTransform(svg.current!.getScreenCTM()!.inverse());
  /** La tecla que hay bajo un punto, con los giros y el zoom ya aplicados por el navegador. */
  const teclaEn = (p: Punto) =>
    document.elementFromPoint(p.x, p.y)?.closest<SVGElement>("[data-id]")?.dataset.id ?? null;

  const soltar = () => {
    const actual = gesto.current;
    if (actual && svg.current?.hasPointerCapture(actual.puntero)) svg.current.releasePointerCapture(actual.puntero);
    gesto.current = null;
    arrastrar(null);
  };

  useEffect(() => {
    const alPulsar = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      soltar();
      elegir(null);
    };
    window.addEventListener("keydown", alPulsar);
    return () => window.removeEventListener("keydown", alPulsar);
  }, []);

  // Otro teclado u otra capa: lo elegido ya no vale.
  useEffect(() => elegir(null), [vista.teclado, vista.capa]);
  useEffect(() => desplazar({ x: 0, y: 0 }), [vista.teclado]);

  useEffect(() => {
    const dibujo = svg.current!;
    const alGirarLaRueda = (e: WheelEvent) => {
      if (!e.ctrlKey) return;
      e.preventDefault();
      const nuevo = acotar(zoom * Math.exp(-e.deltaY / 500));
      // El punto bajo el ratón se queda donde está.
      const p = enDibujo({ x: e.clientX, y: e.clientY });
      const centro = { x: (x0 + x1) / 2 + desplazado.x, y: (y0 + y1) / 2 + desplazado.y };
      const parte = zoom / nuevo;
      desplazar({
        x: p.x + (centro.x - p.x) * parte - (x0 + x1) / 2,
        y: p.y + (centro.y - p.y) * parte - (y0 + y1) / 2,
      });
      ponerZoom(nuevo);
    };
    dibujo.addEventListener("wheel", alGirarLaRueda, { passive: false });
    return () => dibujo.removeEventListener("wheel", alGirarLaRueda);
  });

  const alBajar = (e: React.PointerEvent) => {
    if (e.button !== 0 || gesto.current) return;
    e.preventDefault();
    const desde = { x: e.clientX, y: e.clientY };
    const id = teclaEn(desde);
    gesto.current = id
      ? { que: "tecla", puntero: e.pointerId, id, desde, arrastrando: false }
      : { que: "fondo", puntero: e.pointerId, desde };
    svg.current!.setPointerCapture(e.pointerId);
  };

  const alMover = (e: React.PointerEvent) => {
    const actual = gesto.current;
    if (!actual || actual.puntero !== e.pointerId) return;
    const aqui = { x: e.clientX, y: e.clientY };
    if (actual.que === "fondo") {
      const antes = enDibujo(actual.desde);
      const ahora = enDibujo(aqui);
      actual.desde = aqui;
      desplazar((d) => ({ x: d.x + antes.x - ahora.x, y: d.y + antes.y - ahora.y }));
      return;
    }
    actual.arrastrando ||= Math.hypot(aqui.x - actual.desde.x, aqui.y - actual.desde.y) > 5;
    if (!actual.arrastrando) return;
    const sobre = teclaEn(aqui);
    const en = enDibujo(aqui);
    arrastrar({ de: actual.id, sobre: sobre === actual.id ? null : sobre, en: { x: en.x, y: en.y } });
  };

  const alSubir = (e: React.PointerEvent) => {
    const actual = gesto.current;
    if (!actual || actual.puntero !== e.pointerId) return;
    soltar();
    if (actual.que !== "tecla") return;
    if (actual.arrastrando) {
      const destino = teclaEn({ x: e.clientX, y: e.clientY });
      if (destino && destino !== actual.id) intercambiar(actual.id, destino);
      elegir(null);
    } else if (elegida && elegida !== actual.id) {
      intercambiar(elegida, actual.id);
      elegir(null);
    } else {
      elegir(elegida ? null : actual.id);
    }
  };

  const llevada = arrastre && vista.teclas.find((t) => t.id === arrastre.de);

  return (
    <svg ref={svg} className={`teclado por-${colores}`} viewBox={caja} onPointerDown={alBajar} onPointerMove={alMover}
      onPointerUp={alSubir} onPointerCancel={soltar} role="img" aria-label="Teclado">
      {vista.grupos.map((grupo, n) => (
        <g key={n} transform={`rotate(${grupo.angulo} ${grupo.pivote[0]} ${grupo.pivote[1]})`}>
          {vista.teclas.filter((t) => t.grupo === n).map((t) => (
            <Una key={t.id} t={t} colores={colores}
              estado={t.id === arrastre?.sobre ? "destino" : t.id === arrastre?.de || t.id === elegida ? "elegida" : ""} />
          ))}
        </g>
      ))}
      {llevada && (
        <g className="llevada" transform={`translate(${arrastre.en.x} ${arrastre.en.y - 0.7})`}>
          <rect x={-0.5} y={-0.4} width={1} height={0.8} rx={0.12} />
          <text dy="0.35em">{llevada.texto}</text>
        </g>
      )}
    </svg>
  );
}

function Una({ t, colores, estado }: { t: Tecla; colores: "dedo" | "carga"; estado: string }) {
  const izquierda = t.x - t.w / 2;
  const arriba = t.y - t.h / 2;
  const rectangulos = [[0, 0, t.w, t.h], ...(t.extra ? [t.extra] : [])];
  const pintar = (hueco: number, clase: string, estilo?: React.CSSProperties) =>
    rectangulos.map(([x, y, w, h], i) => (
      <rect key={clase + i} className={clase} style={estilo} x={izquierda + x + hueco} y={arriba + y + hueco}
        width={w - 2 * hueco} height={h - 2 * hueco} rx={0.1} />
    ));
  const relleno = colores === "carga" ? ({ "--carga": `${Math.round(t.intensidad * 100)}%` } as React.CSSProperties) : undefined;
  const larga = (t.texto?.length ?? 0) > 2;
  const letra = larga ? Math.min(0.25, (t.w * 1.5) / t.texto!.length) : 0.42;
  return (
    <g data-id={t.id} className={`tecla dedo-${t.dedo?.slice(1) ?? "no"} ${t.clase ?? "vacia"} ${estado}`}
      transform={`rotate(${t.giro} ${t.x} ${t.y})`}>
      {pintar(0.04, "borde")}
      {pintar(estado ? 0.13 : 0.07, "cara", relleno)}
      <text x={t.x} y={t.y} dy="0.35em" fontSize={letra}>{t.texto}</text>
    </g>
  );
}
