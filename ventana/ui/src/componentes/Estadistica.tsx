import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent, type MouseEvent } from "react";
import { api, type Column, type Project, type Table, type TableExport, type TableRow, type Target } from "../api.ts";
import { comoTexto } from "../rotulos.ts";
import { contiene, cuantas, ninguna, pulsa, type Seleccion } from "../seleccion.ts";
import { ariaDe, comparable, ordena, pedidoInicial } from "../tabla.ts";
import type { Textos } from "../textos/es.ts";
import { tramos } from "../tramos.ts";
import { alturaDe, aLaVista, filaTras, primeraEntera, scrollDe, tramoVisible, type Lista } from "../virtual.ts";
import { Menu } from "./Menu.tsx";
import { archivo } from "./Metricas.tsx";
import { Patron } from "./Patron.tsx";

/** El mayor alto que se da a la tabla: los navegadores no admiten cualquiera. */
const ALTO_MAXIMO = 10_000_000;
/** Cuántas filas se copian de una vez como mucho. */
const COPIA_MAXIMA = 100_000;

export const claveDe = (target: Target) => `${target.kind} ${target.version} ${target.name}`;

export function Estadistica(props: {
  /** Se ha visto ya: hasta entonces no se calcula nada. */
  visitada: boolean;
  /** Sube cuando hay que volver a pedirlo todo. */
  version: number;
  proyecto: Project | null;
  elegido: Target | null;
  textos: Textos;
  hace: (accion: () => Promise<unknown>) => unknown;
  avisa: (texto: string, error?: boolean, detalles?: string[], pasajero?: boolean) => void;
  alAbrirProyecto: () => void;
  alImportar: () => void;
}) {
  const { textos, proyecto, elegido, hace } = props;
  const t = textos.estadistica;
  const [pedido, setPedido] = useState(pedidoInicial);
  const [buscado, setBuscado] = useState("");
  const [tabla, setTabla] = useState<Table | null>(null);
  const [familias, setFamilias] = useState<string[]>([]);
  const [alcance, setAlcance] = useState<TableExport["what"]>("view");

  // En otro proyecto no se compara con nada; en el mismo, si el texto sigue.
  const ruta = useRef(proyecto?.path);
  useEffect(() => {
    const textos = ruta.current === proyecto?.path ? (proyecto?.targets ?? []) : [];
    ruta.current = proyecto?.path;
    setPedido((p) => comparable(p, textos, elegido));
  }, [proyecto, elegido]);

  // Se espera un poco antes de buscar lo que se está escribiendo.
  useEffect(() => {
    const espera = setTimeout(() => setPedido((p) => (p.search === buscado ? p : { ...p, search: buscado })), 200);
    return () => clearTimeout(espera);
  }, [buscado]);

  useEffect(() => {
    if (props.visitada) void hace(() => api.explore(pedido));
  }, [props.visitada, pedido, proyecto]);

  useEffect(() => {
    if (!props.visitada) return;
    let vigente = true;
    void api.table().then((nueva) => {
      if (!vigente) return;
      setTabla(nueva);
      if (nueva.families.length > 0) setFamilias(nueva.families);
    });
    return () => {
      vigente = false;
    };
  }, [props.visitada, props.version, pedido, proyecto, elegido]);

  const sinTextos = proyecto !== null && proyecto.targets.length === 0;
  const estado = tabla?.state;
  const falta = !proyecto || estado === "no_project" ? "proyecto" : !elegido || estado === "no_text" ? "texto" : null;
  const calculando = estado === "computing";
  const alDia = estado === "current" && buscado === pedido.search;
  const comparados = proyecto?.targets.filter((x) => !elegido || claveDe(x) !== claveDe(elegido)) ?? [];

  const { filas, seleccion, setSeleccion, almacen, cuerpo, lista, desplazado, setDesplazado } = useFilas(tabla);
  const total = tabla?.total ?? 0;
  const elegidas = cuantas(seleccion);

  const copia = () =>
    hace(async () => {
      if (elegidas === 0) return;
      if (elegidas > COPIA_MAXIMA) return props.avisa(t.copiaGrande(COPIA_MAXIMA), true);
      const copiadas = await almacen.todas(seleccion.rangos);
      if (!copiadas) return props.avisa(t.copiaCambiada, true);
      await navigator.clipboard.writeText(comoTexto(copiadas)).catch(() => {
        throw { kind: "refused", message: t.sinPortapapeles };
      });
      props.avisa(t.copiadas(copiadas.length), false, [], true);
    });

  const exporta = (format: TableExport["format"]) =>
    hace(async () => {
      const avisos = await api.exportTable({ what: alcance, format });
      if (avisos) props.avisa(textos.avisos.exportado, false, avisos);
    });

  const trae = (fila: number) => {
    const elemento = cuerpo.current!;
    elemento.scrollTop = aLaVista(lista, fila, elemento.scrollTop);
  };

  const teclea = (event: KeyboardEvent) => {
    const control = event.ctrlKey || event.metaKey;
    if (control && event.key.toLowerCase() === "c") {
      event.preventDefault();
      return void copia();
    }
    if (control && event.key.toLowerCase() === "a") {
      event.preventDefault();
      return setSeleccion({ rangos: total ? [[0, total]] : [], ancla: 0, actual: 0 });
    }
    if (total === 0) return;
    // Sin nada elegido, se empieza por la primera a la vista.
    const desde = elegidas ? seleccion.actual : primeraEntera(lista, desplazado);
    const nueva = filaTras(event.key, desde, lista);
    if (nueva === null) return;
    event.preventDefault();
    setSeleccion(pulsa(seleccion, nueva, { mayus: event.shiftKey }));
    // Inicio y Fin llevan al extremo exacto.
    if (event.key === "Home" || event.key === "End") cuerpo.current!.scrollTop = scrollDe(lista, nueva);
    else trae(nueva);
  };

  const elige = (event: MouseEvent, fila: number) => {
    setSeleccion(pulsa(seleccion, fila, { mayus: event.shiftKey, control: event.ctrlKey || event.metaKey }));
  };

  const columnas = tabla?.columns ?? [];
  const tramo = tramoVisible(lista, desplazado);
  const titulo = (column: Column) =>
    column === "share_a" && tabla?.label
      ? t.enTexto(tabla.label)
      : column === "share_b" && tabla?.compared
        ? t.enTexto(tabla.compared)
        : t.columnas[column];

  return (
    <div className="estadistica">
      <div className="herramientas">
        <label className="grupo">
          {t.familia}
          <select value={pedido.family} disabled={!!falta} onChange={(e) => setPedido({ ...pedido, family: e.target.value })}>
            {(familias.includes(pedido.family) ? familias : [pedido.family, ...familias]).map((f) => (
              <option key={f} value={f}>
                {t.nombreDeFamilia(f)}
              </option>
            ))}
          </select>
        </label>
        <label className="grupo buscar">
          {t.buscar}
          <input type="search" value={buscado} disabled={!!falta} spellCheck={false} autoComplete="off" placeholder={t.buscarAyuda} title={t.buscarInvisibles} onChange={(e) => setBuscado(e.target.value)} />
        </label>
        <label className="grupo">
          <input type="checkbox" checked={pedido.invisible} disabled={!!falta} onChange={(e) => setPedido({ ...pedido, invisible: e.target.checked })} />
          {t.invisibles}
        </label>
        <label className="grupo">
          {t.decimales}
          <select value={pedido.decimals} disabled={!!falta} onChange={(e) => setPedido({ ...pedido, decimals: Number(e.target.value) })}>
            {[0, 1, 2, 3, 4, 5, 6, 7, 8].map((n) => (
              <option key={n}>{n}</option>
            ))}
          </select>
        </label>
        <label className="grupo">
          {t.comparar}
          <select
            className="comparado"
            value={pedido.compare ? claveDe(pedido.compare) : ""}
            disabled={!!falta}
            onChange={(e) => {
              setPedido({ ...pedido, compare: comparados.find((x) => claveDe(x) === e.target.value) ?? null });
            }}
          >
            <option value="">{t.sinComparar}</option>
            {comparados.map((x) => (
              <option key={claveDe(x)} value={claveDe(x)}>
                {x.label}
              </option>
            ))}
          </select>
        </label>
        <Menu titulo={t.exportar}>
          {(cerrar) =>
            pedido.compare ? (
              <p className="nota-menu">{t.noSeExporta}</p>
            ) : !alDia || falta ? (
              <p className="nota-menu">{t.sinCifras}</p>
            ) : (
              <>
                {(["view", "all"] as const).map((que) => (
                  <label key={que} className="opcion-menu">
                    <input type="radio" name="alcance" checked={alcance === que} onChange={() => setAlcance(que)} />
                    {t.alcance[que]}
                  </label>
                ))}
                {(["csv", "tsv", "html"] as const).map((formato) => (
                  <button
                    type="button"
                    key={formato}
                    onClick={() => {
                      cerrar();
                      void exporta(formato);
                    }}
                  >
                    {t.formatos[formato]}
                  </button>
                ))}
                <p className="nota-menu">{t.riesgo}</p>
              </>
            )
          }
        </Menu>
        <button type="button" disabled={elegidas === 0} title={t.copiarAyuda} onClick={() => void copia()}>
          {t.copiar}
        </button>
      </div>

      {falta ? (
        <div className="vacio-estadistica">
          <p>{falta === "proyecto" ? t.sinProyecto : sinTextos ? t.sinTextos : t.sinTexto}</p>
          <div className="botones-centro">
            {falta === "proyecto" && (
              <button type="button" onClick={props.alAbrirProyecto}>
                {textos.texto.abrirProyecto}
              </button>
            )}
            <button type="button" className="principal" onClick={props.alImportar}>
              {textos.importar.abrir}
            </button>
          </div>
        </div>
      ) : (
        <>
          <p className="resumen">
            {tabla && estado !== "error" && tabla.label && (
              <span>
                <strong>{tabla.label}</strong>
                {tabla.compared && ` ${t.frente(tabla.compared)}`} · {t.total(tabla.total)}
                {tabla.distinct !== null && ` · ${t.distintos(tabla.distinct)}`}
                {tabla.windows !== null && ` · ${t.ventanas(tabla.windows)}`}
                {elegidas > 0 && ` · ${t.elegidas(elegidas)}`}
              </span>
            )}
            <span role="status">{calculando ? textos.metricas.calculando : ""}</span>
          </p>
          {tabla && tabla.notes.length > 0 && (
            <ul className="notas">
              {tabla.notes.map((nota) => (
                <li key={nota}>{nota}</li>
              ))}
            </ul>
          )}
          {estado === "error" && (
            <p role="alert" className="error relleno-lateral">
              {tabla!.message}
            </p>
          )}
        </>
      )}

      <div
        className={`tabla ${calculando ? "antes" : ""} ${falta || estado === "error" || !columnas.length ? "nada" : ""}`}
        role="grid"
        aria-label={t.tabla}
        aria-rowcount={total + 1}
        aria-multiselectable="true"
        aria-busy={calculando}
        data-columnas={columnas.length}
      >
        <div
          className="cuerpo"
          ref={cuerpo}
          tabIndex={0}
          onScroll={(e) => setDesplazado(e.currentTarget.scrollTop)}
          onKeyDown={teclea}
        >
          <div className="fila-tabla cabecera-tabla" role="row" style={{ height: lista.fila }}>
            {columnas.map((column) => (
              <div key={column} role="columnheader" aria-sort={ariaDe(tabla!, column)}>
                <button type="button" title={titulo(column)} onClick={() => setPedido(ordena(pedido, tabla!, column))}>
                  <span>{titulo(column)}</span>
                  <span aria-hidden="true" className="flecha">
                    {{ ascending: "▲", descending: "▼", none: "" }[ariaDe(tabla!, column)]}
                  </span>
                </button>
              </div>
            ))}
          </div>
          <div className="lienzo" style={{ height: alturaDe(lista) }}>
            <div style={{ transform: `translateY(${tramo.arriba}px)` }}>
              {Array.from({ length: Math.max(0, tramo.hasta - tramo.desde) }, (_, i) => {
                const n = tramo.desde + i;
                const fila = filas(n);
                const marcada = contiene(seleccion, n);
                return (
                  <div
                    key={n}
                    role="row"
                    aria-rowindex={n + 2}
                    aria-selected={marcada}
                    className={`fila-tabla ${marcada ? "marcada" : ""} ${n % 2 ? "impar" : ""}`}
                    style={{ height: lista.fila }}
                    onMouseDown={(e) => elige(e, n)}
                  >
                    {fila &&
                      [fila.pattern, ...fila.cells].map((celda, c) => (
                        <div role="gridcell" key={c}>
                          {c === 0 ? <Patron patron={celda} nombres={textos.invisibles} /> : celda}
                        </div>
                      ))}
                  </div>
                );
              })}
            </div>
          </div>
        </div>
        {estado === "current" && total === 0 && <p className="sin-filas">{t.sinFilas}</p>}
        {calculando && total === 0 && <p className="sin-filas">{textos.metricas.calculando}</p>}
      </div>
      {proyecto && !falta && <p className="pie ruta" title={proyecto.path}>{t.pie(archivo(proyecto.path))}</p>}
    </div>
  );
}

/** Las filas a la vista, pedidas por tramos, lo elegido y la barra. */
function useFilas(tabla: Table | null) {
  const revision = tabla?.revision ?? 0;
  const total = tabla?.total ?? 0;
  const cuerpo = useRef<HTMLDivElement>(null);
  const [desplazado, setDesplazado] = useState(0);
  const [medida, setMedida] = useState({ fila: 28, vista: 0 });
  const [, setLlegadas] = useState(0);
  const [elegido, setElegido] = useState({ revision: 0, seleccion: ninguna });
  const [almacen] = useState(() =>
    tramos<TableRow>({
      tamano: 100,
      pide: (desde, hasta) => api.rows(desde, hasta),
      llega: () => setLlegadas((n) => n + 1),
    }),
  );
  // Antes de pintar: así no se ve ni una fila del resultado anterior.
  almacen.de(revision, total);

  useLayoutEffect(() => {
    const elemento = cuerpo.current!;
    const mide = () => {
      // La fila crece con la letra.
      const fila = 2 * parseFloat(getComputedStyle(document.documentElement).fontSize);
      // La cabecera ocupa una fila de lo que se ve.
      setMedida({ fila, vista: Math.max(0, elemento.clientHeight - fila) });
    };
    mide();
    const observador = new ResizeObserver(mide);
    observador.observe(elemento);
    return () => observador.disconnect();
  }, []);

  const lista: Lista = { total, maximo: ALTO_MAXIMO, ...medida };
  const tramo = tramoVisible(lista, desplazado);
  useEffect(() => almacen.quiere(tramo.desde, tramo.hasta), [revision, total, tramo.desde, tramo.hasta]);

  // Otro resultado: lo elegido era de las filas de antes, y se empieza arriba.
  const seleccion: Seleccion = elegido.revision === revision ? elegido.seleccion : ninguna;
  const vistaDe = useRef("");
  const consulta = tabla ? [tabla.label, tabla.compared, tabla.family, tabla.sorted, tabla.ascending, tabla.total].join("|") : "";
  useLayoutEffect(() => {
    if (!consulta || consulta === vistaDe.current) return;
    vistaDe.current = consulta;
    cuerpo.current!.scrollTop = 0;
    setDesplazado(0);
  }, [consulta]);

  return {
    filas: almacen.fila,
    seleccion,
    setSeleccion: (seleccion: Seleccion) => setElegido({ revision, seleccion }),
    almacen,
    cuerpo,
    lista,
    desplazado,
    setDesplazado,
  };
}
