import { useEffect, useRef, useState, type ReactNode } from "react";
import { parteALaVista } from "../indice.ts";

export interface Entrada {
  id: string;
  nombre: string;
  /** El rótulo del grupo, antes de la primera entrada de cada uno. */
  grupo?: string;
}

/**
 * Un índice a la izquierda y, a la derecha, todo en una sola lista que se
 * desplaza. Cada parte lleva `data-parte` con el `id` de su entrada y puede
 * tomar el foco: elegirla en el índice la sube y se lo da.
 *
 * Con `eleccion`, en cambio, el índice elige qué se ve a la derecha y marca lo
 * elegido.
 */
export function ConIndice(props: {
  /** El nombre del índice para lectores de pantalla. */
  nombre: string;
  entradas: Entrada[];
  clase?: string;
  eleccion?: { actual: string; alElegir: (id: string) => void };
  children: ReactNode;
}) {
  const caja = useRef<HTMLDivElement>(null);
  const pedida = useRef<number | null>(null);
  const [actual, setActual] = useState(0);

  const partes = () => props.entradas.map((e) => caja.current!.querySelector<HTMLElement>(`[data-parte="${e.id}"]`));
  const inicio = (parte: HTMLElement | null) =>
    parte ? parte.getBoundingClientRect().top - caja.current!.getBoundingClientRect().top + caja.current!.scrollTop : 0;
  const mira = () => {
    const { scrollTop, scrollHeight, clientHeight } = caja.current!;
    setActual(parteALaVista(partes().map(inicio), scrollTop, scrollHeight - clientHeight, pedida.current));
  };
  // Lo que hay dentro puede cambiar de alto sin desplazarse.
  useEffect(() => {
    if (!props.eleccion) mira();
  });

  return (
    <div className={props.clase ? `con-indice ${props.clase}` : "con-indice"}>
      <nav aria-label={props.nombre}>
        <ul>
          {props.entradas.map((entrada, i) => (
            <li key={entrada.id}>
              {entrada.grupo && entrada.grupo !== props.entradas[i - 1]?.grupo && <p className="grupo-del-indice">{entrada.grupo}</p>}
              <button
                type="button"
                aria-current={(props.eleccion ? entrada.id === props.eleccion.actual : i === actual) ? "true" : undefined}
                onClick={() => {
                  if (props.eleccion) return props.eleccion.alElegir(entrada.id);
                  const parte = partes()[i];
                  if (!parte) return;
                  pedida.current = i;
                  caja.current!.scrollTop = inicio(parte);
                  parte.focus({ preventScroll: true });
                  mira();
                }}
              >
                {entrada.nombre}
              </button>
            </li>
          ))}
        </ul>
      </nav>
      <div ref={caja} className="contenido" tabIndex={0} onScroll={mira}>
        {props.children}
      </div>
    </div>
  );
}
