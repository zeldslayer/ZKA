import type { Figure, Load, Options, Project, Recent, Results, Target } from "../api.ts";
import { along } from "../color.ts";
import { esquema, type Dedo, type Tema } from "../colores.ts";
import { columnaDeDiferencia, partesDeDiferencia } from "../rotulos.ts";
import type { Textos } from "../textos/es.ts";
import { Menu } from "./Menu.tsx";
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

function Diferencia({ figura, textos }: { figura: Figure; textos: Textos["metricas"] }) {
  return (
    <span className="delta">
      {figura.delta === null ? (
        <>
          <span aria-hidden="true">—</span>
          <span className="solo-lector">{textos.noDisponible}</span>
        </>
      ) : (
        partesDeDiferencia(figura.delta).map((parte, i) => parte && <span key={i} className={i === 0 ? "menos" : ""}>{parte}</span>)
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

function ElegirOpciones(props: { opciones: Options; textos: Textos; alCambiar: (opciones: Options) => void }) {
  const t = props.textos.opciones;
  const grupo = <V extends string>(titulo: string, nombres: Record<V, string>, valor: V, alElegir: (v: V) => void) => (
    <fieldset>
      <legend>{titulo}</legend>
      {(Object.keys(nombres) as V[]).map((v) => (
        <label key={v}>
          <input type="radio" name={titulo} checked={valor === v} onChange={() => alElegir(v)} />
          {nombres[v]}
        </label>
      ))}
    </fieldset>
  );
  const o = props.opciones;
  const pon = (cambio: Partial<Options>) => props.alCambiar({ ...o, ...cambio });
  return (
    <Menu titulo={props.textos.texto.opciones}>
      {() => (
        <div className="opciones">
          {grupo(t.ambito, t.scope, o.scope, (scope) => pon({ scope }))}
          {grupo(t.pulgares, t.thumbs, o.thumbs, (thumbs) => pon({ thumbs }))}
          {grupo(t.shift, t.mano, o.shift, (shift) => pon({ shift }))}
          {grupo(t.bloq, t.caps, o.caps_lock ? "si" : "no", (v) => pon({ caps_lock: v === "si" }))}
        </div>
      )}
    </Menu>
  );
}

export function Metricas(props: {
  resultados: Results | null;
  archivoDelTeclado: string | null;
  proyecto: Project | null;
  elegido: Target | null;
  opciones: Options;
  recientes: Recent;
  colores: Colores;
  tema: Tema;
  textos: Textos;
  alAbrirProyecto: () => void;
  alAbrirUltimoProyecto: () => void;
  alAbrirUltimoTeclado: () => void;
  alCerrarProyecto: () => void;
  alElegir: (target: Target | null) => void;
  alCambiarOpciones: (opciones: Options) => void;
  alVerTodas: () => void;
}) {
  const { textos, resultados, proyecto, recientes } = props;
  const t = textos.texto;
  const m = textos.metricas;
  const calculando = resultados?.state === "computing";
  const clave = (target: Target) => `${target.kind} ${target.label}`;

  return (
    <aside className="metricas" aria-label={m.nombre}>
      <section className="texto" aria-label={t.nombre}>
        <div className="fila">
          <button type="button" onClick={props.alAbrirProyecto}>
            {t.abrirProyecto}
          </button>
          <ElegirOpciones opciones={props.opciones} textos={textos} alCambiar={props.alCambiarOpciones} />
        </div>
        {proyecto && (
          <>
            <div className="fila">
              <span className="ruta" title={proyecto.path}>
                {archivo(proyecto.path)}
              </span>
              <button type="button" className="discreto" onClick={props.alCerrarProyecto}>
                {t.cerrar}
              </button>
            </div>
            {proyecto.targets.length ? (
              <select
                aria-label={t.elegir}
                value={props.elegido ? clave(props.elegido) : ""}
                onChange={(event) => props.alElegir(proyecto.targets.find((x) => clave(x) === event.target.value) ?? null)}
              >
                <option value="" disabled>
                  {t.elegir}
                </option>
                {proyecto.targets.map((target) => (
                  <option key={clave(target)} value={clave(target)}>
                    {target.label}
                  </option>
                ))}
              </select>
            ) : (
              <p>{t.sinTextos}</p>
            )}
          </>
        )}
      </section>

      {!proyecto && (
        <section className="primera">
          <p>{m.primera}</p>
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
            <caption>
              {m.titulo} <span>{resultados.label}</span>
            </caption>
            <thead>
              <tr>
                <th scope="col">
                  <span className="solo-lector">{m.titulo}</span>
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
          <button type="button" className="ver-todas" onClick={props.alVerTodas}>
            {m.verTodas}
          </button>
        </div>
      )}
    </aside>
  );
}
