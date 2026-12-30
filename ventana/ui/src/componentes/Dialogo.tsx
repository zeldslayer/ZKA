import { useEffect, useId, useRef, type ReactNode } from "react";
import { repon } from "../pila.ts";

/** Los que hay a la vista, de abajo arriba. */
const pila: HTMLDialogElement[] = [];

/** Un diálogo sobre la ventana. Esc hace lo que `alCancelar`. */
export function Dialogo(props: {
  titulo: string;
  clase?: string;
  alCancelar: () => void;
  children: ReactNode;
}) {
  const caja = useRef<HTMLDialogElement>(null);
  const titulo = useId();
  /** Dónde estaba el foco, para devolverlo si el diálogo se vuelve a abrir. */
  const ultimo = useRef<HTMLElement | null>(null);
  useEffect(() => {
    const dialogo = caja.current!;
    const antes = document.activeElement as HTMLElement | null;
    // El foco, en su primer botón o en lo que se diga: Intro lo pulsa.
    const primero = dialogo.querySelector<HTMLElement>("[data-foco]") ?? dialogo.querySelector("button");
    primero?.setAttribute("autofocus", "");
    dialogo.showModal();
    primero?.focus();
    pila.push(dialogo);
    return () => {
      // Antes de cerrarlo: lo que cierra el programa no se repone.
      pila.splice(pila.indexOf(dialogo), 1);
      dialogo.close();
      antes?.focus();
    };
  }, []);
  return (
    <dialog
      ref={caja}
      className={props.clase}
      aria-labelledby={titulo}
      onCancel={(event) => {
        event.preventDefault();
        props.alCancelar();
      }}
      // Un segundo Esc lo cierra el navegador sin preguntar: se repone.
      onClose={(event) => {
        if (event.target !== caja.current) return;
        const estaba = ultimo.current;
        repon(pila);
        estaba?.focus();
      }}
      onFocus={(event) => (ultimo.current = event.target as HTMLElement)}
    >
      <h2 id={titulo}>{props.titulo}</h2>
      {props.children}
    </dialog>
  );
}
