import { LEVELS, type Level, type Recent, type Start, type View } from "../api.ts";
import type { Textos } from "../textos/es.ts";
import { Menu } from "./Menu.tsx";
import { archivo } from "./Metricas.tsx";
import { acota, ZOOM_MAX, ZOOM_MIN, type Colores } from "./Teclado.tsx";

/** El nombre del teclado, su archivo y si tiene cambios. */
export function Documento({ vista, textos }: { vista: View; textos: Textos["barra"] }) {
  return (
    <p className="documento" title={vista.path ?? textos.sinArchivo}>
      <strong>{vista.name}</strong> <span>{vista.path ? archivo(vista.path) : textos.sinArchivo}</span>
      {vista.dirty && <span className="cambios">{textos.cambios}</span>}
    </p>
  );
}

export function Barra(props: {
  vista: View;
  presets: Start["presets"];
  recientes: Recent;
  capa: string | null;
  nivel: Level;
  soloNivel: boolean;
  colores: Colores;
  zoom: number;
  textos: Textos;
  menuAbrir: boolean;
  alMenuAbrir: (abierto: boolean) => void;
  alAbrirPreset: (preset: string) => void;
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
  alZoom: (zoom: number) => void;
}) {
  const { vista, textos, recientes } = props;
  const t = textos.barra;
  const a = textos.atajos;
  const segmentos = <V extends string>(titulo: string, opciones: [V, string][], valor: V, alElegir: (v: V) => void) => (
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

  return (
    <header className="barra" aria-label={t.nombre}>
      <div className="grupo">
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
                <button type="button" disabled={!recientes.keyboard && !recientes.project} onClick={hace(props.alOlvidar)}>
                  {t.olvidar}
                </button>
                <p className="titulo-menu">{t.deFabrica}</p>
                <div className="fabrica">
                  {props.presets.map((p) => (
                    <button type="button" key={p.preset} onClick={hace(() => props.alAbrirPreset(p.preset))}>
                      {p.name}
                    </button>
                  ))}
                </div>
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
        {segmentos<Colores>(t.colores, [["dedo", t.porDedo], ["carga", t.porCarga]], props.colores, props.alColores)}
      </div>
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
    </header>
  );
}
