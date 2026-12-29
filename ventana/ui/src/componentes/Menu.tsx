import { useEffect, useRef, useState, type ReactNode } from "react";

/** Un botón que despliega algo debajo; Esc o pulsar fuera lo cierran. */
export function Menu(props: {
  titulo: string;
  abierto?: boolean;
  alCambiar?: (abierto: boolean) => void;
  children: (cerrar: () => void) => ReactNode;
}) {
  const [propio, setPropio] = useState(false);
  const abierto = props.abierto ?? propio;
  const poner = props.alCambiar ?? setPropio;
  const caja = useRef<HTMLDivElement>(null);
  const boton = useRef<HTMLButtonElement>(null);

  const cerrar = () => {
    poner(false);
    boton.current?.focus();
  };

  useEffect(() => {
    if (!abierto) return;
    caja.current?.querySelector<HTMLElement>(".desplegable :is(button:enabled, input)")?.focus();
    const fuera = (event: PointerEvent) => {
      if (!caja.current?.contains(event.target as Node)) poner(false);
    };
    document.addEventListener("pointerdown", fuera);
    return () => document.removeEventListener("pointerdown", fuera);
  }, [abierto]);

  return (
    <div
      className="menu"
      ref={caja}
      onKeyDown={(event) => {
        if (!abierto) return;
        if (event.key === "Escape") {
          event.stopPropagation();
          cerrar();
        }
        const botones = [...(caja.current?.querySelectorAll<HTMLElement>(".desplegable button:enabled") ?? [])];
        const paso = { ArrowDown: 1, ArrowUp: -1 }[event.key as "ArrowDown" | "ArrowUp"];
        if (paso && botones.length) {
          event.preventDefault();
          const aqui = botones.indexOf(document.activeElement as HTMLElement);
          botones[(aqui + paso + botones.length) % botones.length]?.focus();
        }
      }}
    >
      <button ref={boton} type="button" aria-expanded={abierto} onClick={() => poner(!abierto)}>
        {props.titulo} <span aria-hidden="true">▾</span>
      </button>
      {abierto && <div className="desplegable">{props.children(cerrar)}</div>}
    </div>
  );
}
