import type { Results } from "../api.ts";
import type { Textos } from "../textos/es.ts";
import { Dialogo } from "./Dialogo.tsx";

export function VerTodas(props: { resultados: Results | null; textos: Textos; alCerrar: () => void }) {
  const { resultados, textos } = props;
  const antes = !resultados?.sections_current;
  return (
    <Dialogo titulo={textos.todas.titulo} clase="todas" alCancelar={props.alCerrar}>
      <button type="button" className="cerrar" onClick={props.alCerrar}>
        {textos.todas.cerrar}
      </button>
      <p role="status" className="estado">
        {antes && resultados?.state !== "error" ? textos.metricas.calculando : ""}
      </p>
      {resultados?.state === "error" && <p className="error">{resultados.message}</p>}
      <div className={antes ? "secciones antes" : "secciones"} tabIndex={0}>
        {resultados?.sections.map((seccion, i) => (
          <section key={i}>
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
          </section>
        ))}
      </div>
    </Dialogo>
  );
}
