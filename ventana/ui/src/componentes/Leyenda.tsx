import type { View } from "../api.ts";
import { esquema, type Dedo, type Tema } from "../colores.ts";
import { sinCarga } from "../rotulos.ts";
import type { Textos } from "../textos/es.ts";
import type { Colores } from "./Teclado.tsx";

export function Leyenda(props: { vista: View; colores: Colores; tema: Tema; textos: Textos["leyenda"]; hayProyecto: boolean; hayTexto: boolean }) {
  const { textos, tema, vista } = props;
  if (props.colores === "dedo") {
    const de = esquema.dedos[tema];
    const grupos: [string, Dedo | null][] = [
      [textos.meniques, "LP"],
      [textos.anulares, "LR"],
      [textos.corazones, "LM"],
      [textos.indiceIzquierdo, "LI"],
      [textos.indiceDerecho, "RI"],
      [textos.pulgares, "LT"],
      [textos.sinDedo, null],
    ];
    return (
      <ul className="leyenda dedos" aria-label={textos.dedos}>
        {grupos.map(([nombre, dedo]) => (
          <li key={nombre}>
            <span className="muestra" style={{ background: dedo ? de.dedos[dedo] : de.sinDedo }} />
            {nombre}
          </li>
        ))}
      </ul>
    );
  }
  if (!vista.scale.length) return <p className="leyenda">{sinCarga(props.hayProyecto, props.hayTexto, textos)}</p>;
  return (
    <div className="leyenda carga">
      <span>
        {textos.carga}
        {!vista.load_current && ` (${textos.deAntes})`}
      </span>
      <ol>
        {vista.scale.map((porcentaje, i) => (
          <li key={i}>
            <span className="muestra" style={{ background: esquema.carga[tema][i] }} />
            {porcentaje}
          </li>
        ))}
      </ol>
    </div>
  );
}
