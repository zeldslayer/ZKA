import { nombresDe, trozos, type Signo } from "../patron.ts";

/** Trazos propios: así se ven igual con cualquier tipo de letra. */
const TRAZOS: Record<Signo, string> = {
  espacio: "M3 9v4h14V9",
  enter: "M16 4v7H4M8 7l-4 4 4 4",
  tabulador: "M3 10h11M10 6l4 4-4 4M17 5v10",
};

/** Un patrón de la tabla: `s ⏎ (Enter, salto de línea)`. */
export function Patron(props: { patron: string; nombres: Record<string, string> }) {
  const nombres = nombresDe(props.patron, props.nombres);
  return (
    <>
      {trozos(props.patron).map((trozo, i) => {
        if ("texto" in trozo) return trozo.texto;
        return (
          <span key={i} className="signo">
            {trozo.signo ? (
              <svg viewBox="0 0 20 20" aria-hidden="true">
                <path d={TRAZOS[trozo.signo]} />
              </svg>
            ) : (
              trozo.codigo
            )}
          </span>
        );
      })}
      {nombres.length > 0 && <span className="nombre-signo"> ({nombres.join(" + ")})</span>}
    </>
  );
}
