import { LEVELS, type Level, type LoadScope, type Recent, type View } from "../api.ts";
import type { Textos } from "../textos/es.ts";
import { Menu } from "./Menu.tsx";
import { archivo } from "./Metricas.tsx";
import { acota, ZOOM_MAX, ZOOM_MIN, type Colores } from "./Teclado.tsx";

function segmentos<V extends string>(titulo: string, opciones: [V, string][], valor: V, alElegir: (v: V) => void) {
  return (
    <fieldset className="segmentos">
      <legend className="solo-lector">{titulo}</legend>
      {opciones.map(([v, nombre]) => (
        <label key={v}>
          <input type="radio" name={titulo} checked={valor === v} onChange={() => alElegir(v)} />
          <span>{nombre}</span>
        </label>
      ))}
    </fieldset>
  );
}

/**
 * La línea de encima del teclado: su nombre, su archivo y si tiene cambios y, a
 * la derecha, cómo se mira.
 */
export function Documento(props: {
  vista: View;
  colores: Colores;
  alcance: LoadScope;
  zoom: number;
  textos: Textos["barra"];
  alCambiar: () => void;
  alAlcance: (alcance: LoadScope) => void;
  alZoom: (zoom: number) => void;
}) {
  const { vista, textos: t } = props;
  return (
    <div className="linea-documento">
      <p className="documento" title={vista.path ?? t.sinArchivo}>
        <button type="button" className="nombre-teclado" aria-label={t.cambiarDe(vista.name)} onClick={props.alCambiar}>
          <strong title={vista.name}>{vista.name}</strong> <em>
            {t.cambiar} <span aria-hidden="true">▾</span>
          </em>
        </button>{" "}
        <span>{vista.path ? archivo(vista.path) : t.sinArchivo}</span>
        {vista.dirty && <span className="cambios">{t.cambios}</span>}
      </p>
      {props.colores === "carga" &&
        segmentos<LoadScope>(t.alcance, [["all", t.alcances.all], ["visible", t.alcances.visible]], props.alcance, props.alAlcance)}
      <div className="grupo" role="group" aria-label={t.zoom}>
        <button type="button" className="icono" aria-label={t.alejar} disabled={props.zoom <= ZOOM_MIN} onClick={() => props.alZoom(acota(props.zoom / 1.2))}>
          −
        </button>
        <button type="button" className="zoom" title={t.ajustar} aria-label={`${t.ajustar}: ${Math.round(props.zoom * 100)} %`} onClick={() => props.alZoom(1)}>
          {Math.round(props.zoom * 100)} %
        </button>
        <button type="button" className="icono" aria-label={t.acercar} disabled={props.zoom >= ZOOM_MAX} onClick={() => props.alZoom(acota(props.zoom * 1.2))}>
          +
        </button>
      </div>
    </div>
  );
}

export function Barra(props: {
  vista: View;
  recientes: Recent;
  capa: string | null;
  nivel: Level;
  soloNivel: boolean;
  colores: Colores;
  textos: Textos;
  menuAbrir: boolean;
  alMenuAbrir: (abierto: boolean) => void;
  alNuevo: () => void;
  alAbrirArchivo: () => void;
  alAbrirUltimo: () => void;
  alOlvidar: () => void;
  alGuardar: () => void;
  alGuardarComo: () => void;
  alExportar: (que: "kle" | "svg" | "png") => void;
  alDeshacer: () => void;
  alRehacer: () => void;
  alCapa: (capa: string | null) => void;
  alNivel: (nivel: Level) => void;
  alSoloNivel: (solo: boolean) => void;
  alColores: (colores: Colores) => void;
}) {
  const { vista, textos, recientes } = props;
  const t = textos.barra;
  const a = textos.atajos;
  return (
    <header className="barra" aria-label={t.nombre}>
      <div className="grupo">
        <button type="button" className="principal" onClick={props.alNuevo}>
          <span aria-hidden="true">+ </span>
          {t.nuevo}
        </button>
        <Menu titulo={t.abrir} abierto={props.menuAbrir} alCambiar={props.alMenuAbrir}>
          {(cerrar) => {
            const hace = (accion: () => void) => () => {
              cerrar();
              accion();
            };
            return (
              <>
                <button type="button" onClick={hace(props.alAbrirArchivo)}>
                  {t.archivo} <kbd>{a.abrir}</kbd>
                </button>
                <button type="button" disabled={!recientes.keyboard} title={recientes.keyboard ?? ""} onClick={hace(props.alAbrirUltimo)}>
                  {recientes.keyboard ? t.ultimo(archivo(recientes.keyboard)) : t.sinUltimo}
                </button>
                <button type="button" onClick={hace(props.alOlvidar)}>
                  {t.olvidar}
                </button>
              </>
            );
          }}
        </Menu>
        <button type="button" title={a.guardar} onClick={props.alGuardar}>
          {t.guardar}
        </button>
        <button type="button" title={a.guardarComo} onClick={props.alGuardarComo}>
          {t.guardarComo}
        </button>
        <Menu titulo={t.exportar}>
          {(cerrar) =>
            (["kle", "svg", "png"] as const).map((que) => (
              <button
                type="button"
                key={que}
                onClick={() => {
                  cerrar();
                  props.alExportar(que);
                }}
              >
                {t[que]}
              </button>
            ))
          }
        </Menu>
      </div>
      <div className="grupo">
        <button type="button" className="icono" title={`${t.deshacer} (${a.deshacer})`} aria-label={t.deshacer} disabled={!vista.can_undo} onClick={props.alDeshacer}>
          ↶
        </button>
        <button type="button" className="icono" title={`${t.rehacer} (${a.rehacer})`} aria-label={t.rehacer} disabled={!vista.can_redo} onClick={props.alRehacer}>
          ↷
        </button>
      </div>
      <label className="grupo">
        {t.capa}
        <select value={props.capa ?? ""} onChange={(event) => props.alCapa(event.target.value || null)}>
          <option value="">{t.base}</option>
          {vista.layers.map((capa) => (
            <option key={capa} value={capa}>
              {capa}
            </option>
          ))}
        </select>
      </label>
      {segmentos(t.nivel, LEVELS.map((l): [Level, string] => [l, textos.niveles[l]]), props.nivel, props.alNivel)}
      <label className="grupo" title={t.soloEsteNivelAyuda}>
        <input type="checkbox" checked={props.soloNivel} onChange={(event) => props.alSoloNivel(event.target.checked)} />
        {t.soloEsteNivel}
      </label>
      <div className="grupo">
        {segmentos<Colores>(t.colores, [["dedo", t.porDedo], ["carga", t.porCarga], ["esfuerzo", t.porEsfuerzo]], props.colores, props.alColores)}
      </div>
    </header>
  );
}
