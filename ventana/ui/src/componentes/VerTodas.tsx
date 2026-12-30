import type { Results, Section } from "../api.ts";
import { partesDe } from "../indice.ts";
import type { Textos } from "../textos/es.ts";
import { ConIndice } from "./ConIndice.tsx";
import { Dialogo } from "./Dialogo.tsx";

function Una({ seccion }: { seccion: Section }) {
  return (
    <div className="seccion">
      <h3>{seccion.title}</h3>
      {seccion.notes.map((nota, j) => (
        <p key={j}>{nota}</p>
      ))}
      {seccion.rows.length > 0 && (
        <table>
          {seccion.headed && (
            <thead>
              <tr>
                {seccion.rows[0]!.map((celda, k) => (
                  <th key={k} scope="col">
                    {celda}
                  </th>
                ))}
              </tr>
            </thead>
          )}
          <tbody>
            {seccion.rows.slice(seccion.headed ? 1 : 0).map((fila, j) => (
              <tr key={j}>
                {fila.map((celda, k) => (
                  <td key={k}>{celda}</td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {seccion.explained.length > 0 && (
        <dl>
          {seccion.explained.map(([nombre, frase]) => (
            <div key={nombre}>
              <dt>{nombre}</dt>
              <dd>{frase}</dd>
            </div>
          ))}
        </dl>
      )}
    </div>
  );
}

export function VerTodas(props: { resultados: Results | null; textos: Textos; alCerrar: () => void }) {
  const { resultados, textos } = props;
  const antes = !resultados?.sections_current;
  const partes = partesDe(resultados?.sections ?? [], textos.todas.indice);
  return (
    <Dialogo titulo={textos.todas.titulo} clase="todas" alCancelar={props.alCerrar}>
      <button type="button" className="cerrar" onClick={props.alCerrar}>
        {textos.todas.cerrar}
      </button>
      <p role="status" className="estado">
        {antes && resultados?.state !== "error" ? textos.metricas.calculando : ""}
      </p>
      {resultados?.state === "error" && <p className="error">{resultados.message}</p>}
      <ConIndice
        nombre={textos.todas.nombreDelIndice}
        entradas={partes.map(({ id, nombre }) => ({ id, nombre }))}
        clase={antes ? "secciones de-antes" : "secciones"}
      >
        {partes.map((parte) => (
          <section key={parte.id} data-parte={parte.id} tabIndex={-1} aria-label={parte.nombre}>
            {parte.secciones.map((seccion) => (
              <Una key={seccion.id} seccion={seccion} />
            ))}
          </section>
        ))}
      </ConIndice>
    </Dialogo>
  );
}
