import type { View } from "../api.ts";
import { esquema, type Dedo, type Tema } from "../colores.ts";
import { sinCarga, tituloDeCarga } from "../rotulos.ts";
import type { Textos } from "../textos/es.ts";
import type { Colores } from "./Teclado.tsx";

export function Leyenda(props: { vista: View; colores: Colores; tema: Tema; todos: Textos; hayProyecto: boolean; hayTexto: boolean }) {
  const { tema, vista } = props;
  const textos = props.todos.leyenda;
  if (props.colores === "dedo") {
    const de = esquema.dedos[tema];
    const grupos: [string, Dedo | null][] = [
      [textos.meniques, "LP"],
      [textos.anulares, "LR"],
      [textos.medios, "LM"],
      [textos.indiceIzquierdo, "LI"],
      [textos.indiceDerecho, "RI"],
      [textos.pulgares, "LT"],
      [textos.sinDedo, null],
    ];
    return (
      <ul className="leyenda dedos" aria-label={textos.dedos}>
        {grupos.map(([nombre, dedo]) => (
          <li key={nombre}>
            <span className="muestra" style={{ background: dedo ? de.otras[dedo] : de.sinDedo }} />
            {nombre}
          </li>
        ))}
        <li>
          <span className="muestra reposo" />
          {textos.reposo}
        </li>
      </ul>
    );
  }
  if (props.colores === "esfuerzo") {
    return (
      <div className="leyenda carga">
        {vista.effort_scale.length > 0 && <span>{vista.effort_title}</span>}
        <ol>
          {vista.effort_scale.map((cifra, i) => (
            <li key={i}>
              <span className="muestra" style={{ background: esquema.carga[tema][i] }} />
              {cifra}
            </li>
          ))}
        </ol>
        {vista.effort_missing && <span>{vista.effort_missing}</span>}
      </div>
    );
  }
  // Con solo lo que se ve y ninguna pulsación no hay escala, pero sí se dice.
  if (!vista.scale.length && vista.visible_note === null) return <p className="leyenda">{sinCarga(props.hayProyecto, props.hayTexto, textos)}</p>;
  return (
    <div className="leyenda carga">
      <span>
        {tituloDeCarga(vista, props.todos)}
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
