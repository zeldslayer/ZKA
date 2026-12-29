import { useEffect, useId, useRef, type ReactNode } from "react";

/** Un diálogo sobre la ventana. Esc hace lo que `alCancelar`. */
export function Dialogo(props: {
  titulo: string;
  clase?: string;
  alCancelar: () => void;
  children: ReactNode;
}) {
  const caja = useRef<HTMLDialogElement>(null);
  const titulo = useId();
  useEffect(() => {
    const dialogo = caja.current!;
    const antes = document.activeElement as HTMLElement | null;
    // El foco, en su primer botón o en el que se diga: Intro lo pulsa.
    const primero = dialogo.querySelector<HTMLButtonElement>("button[data-foco]") ?? dialogo.querySelector("button");
    primero?.setAttribute("autofocus", "");
    dialogo.showModal();
    primero?.focus();
    return () => {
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
    >
      <h2 id={titulo}>{props.titulo}</h2>
      {props.children}
    </dialog>
  );
}
