import { useEffect, useState, useSyncExternalStore, type KeyboardEvent } from "react";
import { api, type Chooser, type OptionGroup, type OptionView } from "../api.ts";
import type { Tema } from "../colores.ts";
import { eleccion, paso, type Elegido } from "../eleccion.ts";
import type { Textos } from "../textos/es.ts";
import { Dialogo } from "./Dialogo.tsx";
import { Previo } from "./Teclado.tsx";

const PESTANAS = ["shapes", "sizes", "letters"] as const;
type Pestana = (typeof PESTANAS)[number];
const PESTANA_DE: Record<OptionView["kind"], Pestana> = { shape: "shapes", size: "sizes", letters: "letters" };

/** Las opciones a la vista, en su orden. */
const botones = (desde: Element) => [...desde.closest("dialog")!.querySelectorAll<HTMLButtonElement>(".lista button")];

export function NuevoTeclado(props: {
  tema: Tema;
  textos: Textos;
  avisa: (error: unknown) => void;
  /** Con ello es «Cambiar de teclado», con lo del abierto marcado. */
  cambiar?: { elegido: Elegido | null };
  alCerrar: () => void;
  alCrear: (elegido: Elegido) => void;
}) {
  const t = props.textos.nuevo;
  const [lista] = useState(() => eleccion<Chooser>(api.chooser, props.avisa, props.cambiar?.elegido ?? null));
  const { vista, changed, busqueda } = useSyncExternalStore(lista.suscribe, lista.foto);
  const [pestana, setPestana] = useState<Pestana>("shapes");
  useEffect(() => lista.abre(), []);

  if (!vista) return null;

  const campo = (desde: Element) => desde.closest("dialog")!.querySelector<HTMLInputElement>("input[type=search]")!;

  /** Con algo buscado, Esc lo quita antes, esté el foco donde esté. */
  const salir = () => {
    if (!busqueda) return props.alCerrar();
    lista.busca("");
    document.querySelector<HTMLInputElement>("dialog.nuevo input[type=search]")?.focus();
  };

  /** Las flechas, Inicio y Fin recorren las opciones; por arriba se vuelve a buscar. */
  const recorre = (event: KeyboardEvent<HTMLElement>) => {
    const todas = botones(event.currentTarget);
    const nueva = paso(event.key, todas.indexOf(event.target as HTMLButtonElement), todas.length);
    if (nueva === null) return;
    event.preventDefault();
    (todas[nueva] ?? campo(event.currentTarget)).focus();
  };

  const opciones = (grupo: OptionView[], enFoco: string | undefined, conGrupo: boolean) =>
    grupo.map((opcion) => (
      <li key={`${opcion.kind}:${opcion.name}`}>
        <button
          type="button"
          data-opcion={`${opcion.kind}:${opcion.name}`}
          aria-pressed={opcion.chosen}
          aria-disabled={opcion.refusal !== null}
          tabIndex={conGrupo || opcion.name === enFoco ? 0 : -1}
          onClick={() => opcion.refusal === null && lista.elige({ kind: opcion.kind, name: opcion.name })}
        >
          <span className="titulo">{opcion.title}</span>
          {(conGrupo || opcion.hint !== null) && (
            <span className="clave">
              {[...(conGrupo ? [t[PESTANA_DE[opcion.kind]], opcion.group] : []), opcion.hint]
                .filter((x, i, todos) => x !== null && todos.indexOf(x) === i)
                .join(" · ")}
            </span>
          )}
          {opcion.refusal !== null && <span className="porque">{opcion.refusal}</span>}
        </button>
      </li>
    ));

  const enPestana = (grupos: OptionGroup[]) => {
    const todas = grupos.flatMap((grupo) => grupo.options);
    // La pestaña entra por la elegida.
    const enFoco = (todas.find((opcion) => opcion.chosen) ?? todas[0])?.name;
    return grupos.map((grupo) => (
      <section key={grupo.title} aria-label={grupo.title}>
        {grupos.length > 1 && <h3>{grupo.title}</h3>}
        <ul>{opciones(grupo.options, enFoco, false)}</ul>
      </section>
    ));
  };

  return (
    <Dialogo titulo={props.cambiar ? t.cambiarTitulo : t.titulo} clase="nuevo" alCancelar={salir}>
      {props.cambiar && <p className="sustituye">{t.sustituye}</p>}
      <div
        className="columnas"
        // Aquí y no en «cancel»: el campo de búsqueda se queda a veces con Esc.
        onKeyDown={(event) => {
          if (event.key !== "Escape") return;
          event.preventDefault();
          salir();
        }}
      >
        <div className="elegir">
          <input
            type="search"
            data-foco
            aria-label={t.buscar}
            placeholder={t.ejemplo}
            value={busqueda}
            onChange={(event) => lista.busca(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === "ArrowDown") {
                event.preventDefault();
                botones(event.currentTarget).find((boton) => boton.tabIndex === 0)?.focus();
              } else if (event.key === "Enter") {
                event.preventDefault();
                if (busqueda) lista.eligePrimero();
              }
            }}
          />
          {vista.found === null ? (
            <>
              <div
                role="tablist"
                aria-label={t.pestanas}
                className="pestanas"
                onKeyDown={(event) => {
                  const aqui = PESTANAS.indexOf(pestana);
                  const tecla = { ArrowLeft: "ArrowUp", ArrowRight: "ArrowDown" }[event.key] ?? event.key;
                  if (tecla !== "ArrowUp" && tecla !== "ArrowDown" && tecla !== "Home" && tecla !== "End") return;
                  event.preventDefault();
                  const otra = PESTANAS[Math.max(paso(tecla, aqui, PESTANAS.length)!, 0)]!;
                  setPestana(otra);
                  document.getElementById(`nuevo-${otra}`)?.focus();
                }}
              >
                {PESTANAS.map((p) => (
                  <button type="button" role="tab" key={p} id={`nuevo-${p}`} aria-controls="nuevo-lista" aria-selected={pestana === p} tabIndex={pestana === p ? 0 : -1} onClick={() => setPestana(p)}>
                    {t[p]}
                  </button>
                ))}
              </div>
              <div role="tabpanel" id="nuevo-lista" aria-labelledby={`nuevo-${pestana}`} className="lista" key={pestana} onKeyDown={recorre}>
                {enPestana(vista[pestana])}
              </div>
            </>
          ) : (
            <div className="lista" aria-label={t.resultados} role="group" onKeyDown={recorre}>
              {vista.found.length ? <ul>{opciones(vista.found, undefined, true)}</ul> : <p>{t.sinResultados}</p>}
            </div>
          )}
        </div>
        <div className="resultado">
          <Previo keys={vista.preview.keys} bounds={vista.preview.bounds} tema={props.tema} textos={props.textos.teclado} nombre={t.previo(vista.line)} />
          <p className="resumen">{vista.line}</p>
          <p className="cambiado" role="status">
            {changed}
          </p>
          <p className="sin-sitio">{vista.unplaced}</p>
          <div className="botones">
            <button type="button" className="principal" onClick={() => props.alCrear(vista.choice)}>
              {props.cambiar ? t.cambiar : t.crear}
            </button>
            <button type="button" onClick={props.alCerrar}>
              {t.cancelar}
            </button>
          </div>
        </div>
      </div>
    </Dialogo>
  );
}
