import { useEffect, useRef, useState, type ReactNode } from "react";
import { parteALaVista } from "../indice.ts";

export interface Entrada {
  id: string;
  nombre: string;
}

/**
 * Un índice a la izquierda y, a la derecha, todo en una sola lista que se
 * desplaza. Cada parte lleva `data-parte` con el `id` de su entrada y puede
 * tomar el foco: elegirla en el índice la sube y se lo da.
 */
export function ConIndice(props: {
  /** El nombre del índice para lectores de pantalla. */
  nombre: string;
  entradas: Entrada[];
  clase?: string;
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
  useEffect(mira);

  return (
    <div className={props.clase ? `con-indice ${props.clase}` : "con-indice"}>
      <nav aria-label={props.nombre}>
        <ul>
          {props.entradas.map((entrada, i) => (
            <li key={entrada.id}>
              <button
                type="button"
                aria-current={i === actual ? "true" : undefined}
                onClick={() => {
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
