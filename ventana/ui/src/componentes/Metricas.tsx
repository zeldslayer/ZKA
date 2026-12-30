import type { Figure, Load, Project, Recent, Results } from "../api.ts";
import { along } from "../color.ts";
import { esquema, type Dedo, type Tema } from "../colores.ts";
import { claseDeDiferencia, columnaDeDiferencia, diferenciaEscrita } from "../rotulos.ts";
import type { Textos } from "../textos/es.ts";
import type { Colores } from "./Teclado.tsx";

/** El último trozo de una ruta, de Windows o no. */
export const archivo = (ruta: string) => ruta.split(/[\\/]/).pop() ?? ruta;

/** Un nombre que, al pasar o enfocar, dice qué cuenta. */
function Nombre({ figura, corto }: { figura: Figure; corto?: string }) {
  const id = `frase-${figura.id}`;
  return (
    <span className="con-frase">
      <span className="nombre" tabIndex={0} aria-describedby={id}>
        {corto ?? figura.name}
      </span>
      <span className="frase" role="tooltip" id={id}>
        {corto && corto !== figura.name && <strong>{figura.name}. </strong>}
        {figura.sentence}
      </span>
    </span>
  );
}

function Cifra({ delta }: { delta: string }) {
  const { escrita, leida } = diferenciaEscrita(delta);
  if (leida === null) return <>{escrita}</>;
  return (
    <>
      <span aria-hidden="true">{escrita}</span>
      <span className="solo-lector">{leida}</span>
    </>
  );
}

function Diferencia({ figura, textos }: { figura: Figure; textos: Textos["metricas"] }) {
  const clase = claseDeDiferencia(figura.delta);
  const ayuda = `delta-${figura.id}`;
  return (
    <span className={`delta ${clase}`}>
      {clase === "igual" ? (
        <>
          <span aria-hidden="true">–</span>
          <span className="solo-lector">{textos.sinCambio}</span>
        </>
      ) : clase === "no-comparable" ? (
        <span className="con-frase">
          <span tabIndex={0} aria-describedby={ayuda}>
            {textos.noComparable}
          </span>
          <span className="frase" role="tooltip" id={ayuda}>
            {textos.noComparableAyuda}
          </span>
        </span>
      ) : (
        <Cifra delta={figura.delta!} />
      )}
    </span>
  );
}

/** «Meñique izquierdo (LP)», sin el código. */
const sinCodigo = (figura: Figure) => figura.name.replace(/ \(..\)$/, "");

function Barras(props: {
  titulo: string;
  filas: Load[];
  colores: Colores;
  tema: Tema;
  textos: Textos["metricas"];
}) {
  return (
    <section>
      <h3>{props.titulo}</h3>
      <ul className="barras">
        {props.filas.map((fila) => {
          const color =
            props.colores === "carga"
              ? along(esquema.carga[props.tema], fila.heat)
              : (esquema.dedos[props.tema].dedos[fila.id as Dedo] ?? "var(--suave)");
          return (
            <li key={fila.id}>
              <Nombre figura={fila} corto={sinCodigo(fila)} />
              <span className="tira" aria-hidden="true">
                <span style={{ width: `${fila.ratio * 100}%`, background: color }} />
              </span>
              <span className="valor">{fila.value}</span>
              <Diferencia figura={fila} textos={props.textos} />
            </li>
          );
        })}
      </ul>
    </section>
  );
}

export function Metricas(props: {
  resultados: Results | null;
  archivoDelTeclado: string | null;
  proyecto: Project | null;
  /** Cuántas opciones no están como de fábrica. */
  cambiadas: number;
  recientes: Recent;
  colores: Colores;
  tema: Tema;
  textos: Textos;
  alAbrirProyecto: () => void;
  alAbrirUltimoProyecto: () => void;
  alAbrirUltimoTeclado: () => void;
  alImportar: () => void;
  alVerOpciones: () => void;
  alVerTodas: () => void;
}) {
  const { textos, resultados, proyecto, recientes } = props;
  const t = textos.texto;
  const m = textos.metricas;
  const calculando = resultados?.state === "computing";

  return (
    <aside className="metricas" aria-label={m.nombre}>
      <div className="titulo">
        <h2>{m.titulo}</h2>
        <button type="button" onClick={props.alVerOpciones}>
          {t.opcionesCambiadas(props.cambiadas)}
        </button>
        {resultados && resultados.main.length > 0 && (
          <button type="button" onClick={props.alVerTodas}>
            {m.verTodas}
          </button>
        )}
      </div>

      {!proyecto && (
        <section className="primera">
          <p>{m.primera}</p>
          <button type="button" onClick={props.alAbrirProyecto}>
            {t.abrirProyecto}
          </button>
          <button type="button" onClick={props.alImportar}>
            {textos.importar.abrir}
          </button>
          {recientes.project && (
            <button type="button" title={recientes.project} onClick={props.alAbrirUltimoProyecto}>
              {t.ultimoProyecto(archivo(recientes.project))}
            </button>
          )}
          {recientes.keyboard && (
            <button type="button" title={recientes.keyboard} onClick={props.alAbrirUltimoTeclado}>
              {t.ultimoTeclado(archivo(recientes.keyboard))}
            </button>
          )}
        </section>
      )}
      {proyecto && resultados?.state === "no_text" && <p>{m.elige}</p>}
      <p role="status" className="estado">
        {calculando ? m.calculando : ""}
      </p>
      {resultados?.state === "error" && (
        <p role="alert" className="error">
          {resultados.message}
        </p>
      )}

      {resultados && resultados.main.length > 0 && (
        <div className={calculando ? "cifras antes" : "cifras"} aria-busy={calculando}>
          <table className="principales">
            <caption className="solo-lector">{m.titulo}</caption>
            <thead>
              <tr>
                <th scope="col">
                  {/* Recortado no ensancha la columna; entero, en su ayuda. */}
                  <span className="del-texto" title={resultados.label ?? undefined}>
                    {resultados.label}
                  </span>
                </th>
                <th scope="col">{m.valor}</th>
                <th scope="col">{columnaDeDiferencia(props.archivoDelTeclado, textos)}</th>
              </tr>
            </thead>
            <tbody>
              {resultados.main.map((figura) => (
                <tr key={figura.id}>
                  <th scope="row">
                    <Nombre figura={figura} corto={(m.cortos as Record<string, string>)[figura.id] ?? figura.name} />
                  </th>
                  <td>{figura.value}</td>
                  <td>
                    <Diferencia figura={figura} textos={m} />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          <Barras titulo={m.dedos} filas={resultados.fingers} colores={props.colores} tema={props.tema} textos={m} />
          <Barras titulo={m.manos} filas={resultados.hands} colores={props.colores} tema={props.tema} textos={m} />
        </div>
      )}
    </aside>
  );
}
