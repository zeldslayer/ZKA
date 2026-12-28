import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";

type Columna = "patron" | "apariciones" | "porcentaje" | "dedos";
type Fila = { patron: string; apariciones: number; porcentaje_texto: string; dedos: string };

const ALTO = 24;
const COLUMNAS: [Columna, string][] = [
  ["patron", "Patrón"], ["apariciones", "Apariciones"], ["porcentaje", "%"], ["dedos", "Dedos"],
];

/** Tabla virtualizada: solo se piden y se pintan las filas a la vista. */
export function Tabla() {
  const [texto, escribir] = useState("");
  const [orden, ordenar] = useState<{ columna: Columna; descendente: boolean }>({ columna: "apariciones", descendente: true });
  const [hallado, apuntar] = useState<{ cuantas: number; vez: number } | null>(null);
  const [arriba, moverse] = useState(0);
  const [alto, medir] = useState(0);
  const [trozo, poner] = useState<{ desde: number; filas: Fila[] }>({ desde: 0, filas: [] });
  const hueco = useRef<HTMLDivElement>(null);
  const vez = useRef(0);

  useEffect(() => {
    const esta = ++vez.current;
    invoke<number>("buscar", { texto, ...orden }).then((cuantas) => {
      if (esta !== vez.current) return;
      hueco.current!.scrollTop = 0;
      moverse(0);
      apuntar({ cuantas, vez: esta });
    });
  }, [texto, orden]);

  useEffect(() => {
    const observador = new ResizeObserver(() => medir(hueco.current!.clientHeight));
    observador.observe(hueco.current!);
    return () => observador.disconnect();
  }, []);

  const desde = Math.floor(arriba / ALTO);
  const hasta = desde + Math.ceil(alto / ALTO) + 1;

  useEffect(() => {
    if (!hallado) return;
    let vigente = true;
    invoke<Fila[]>("filas", { desde, hasta }).then((filas) => vigente && poner({ desde, filas }));
    return () => { vigente = false; };
  }, [hallado, desde, hasta]);

  return (
    <section className="tabla" aria-label="Tabla de patrones">
      <div className="buscar">
        <label>Buscar <input type="search" value={texto} onChange={(e) => escribir(e.target.value)} placeholder="patrón" /></label>
        <span>{hallado ? `${hallado.cuantas} filas` : "Preparando la tabla…"}</span>
      </div>
      <div className="fila cabecera">
        {COLUMNAS.map(([columna, nombre]) => {
          const activa = orden.columna === columna;
          return (
            <button key={columna} aria-pressed={activa}
              onClick={() => ordenar({ columna, descendente: activa && !orden.descendente })}>
              {nombre} {activa ? (orden.descendente ? "▼" : "▲") : ""}
            </button>
          );
        })}
      </div>
      <div className="filas" ref={hueco} onScroll={(e) => moverse(e.currentTarget.scrollTop)}>
        <div style={{ height: (hallado?.cuantas ?? 0) * ALTO }}>
          {trozo.filas.map((f, i) => (
            <div className="fila" key={trozo.desde + i} style={{ top: (trozo.desde + i) * ALTO }}>
              <span>{f.patron}</span><span>{f.apariciones}</span><span>{f.porcentaje_texto}</span><span>{f.dedos}</span>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
