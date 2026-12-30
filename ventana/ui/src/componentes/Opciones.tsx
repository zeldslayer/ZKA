import { useId, useRef } from "react";
import type { Options } from "../api.ts";
import { apagada, cambiadas, deFabrica, valorALaVista, type Opcion } from "../opciones.ts";
import type { Textos } from "../textos/es.ts";
import { ConIndice } from "./ConIndice.tsx";
import { Dialogo } from "./Dialogo.tsx";

function Una(props: {
  opcion: Opcion;
  opciones: Options;
  hayNumerico: boolean;
  textos: Textos["opciones"];
  alElegir: (valor: Opcion["fabrica"]) => void;
}) {
  const { opcion, textos } = props;
  const id = useId();
  const sinElla = apagada(opcion, props.hayNumerico);
  const valor = valorALaVista(props.opciones, opcion, props.hayNumerico);
  const nombreDe = (v: Opcion["fabrica"]) => opcion.valores.find(([uno]) => uno === v)![1];
  return (
    <fieldset disabled={sinElla} aria-describedby={`${id}-explica ${sinElla ? `${id}-motivo ` : ""}${id}-fabrica`}>
      <legend>
        {opcion.nombre}
        {valor !== opcion.fabrica && " "}
        {valor !== opcion.fabrica && <span className="cambiada">{textos.cambiada}</span>}
      </legend>
      <p id={`${id}-explica`} className="explica">
        {opcion.explica}
      </p>
      <div className="valores">
        {opcion.valores.length > 3 ? (
          <select
            aria-label={opcion.nombre}
            value={String(valor)}
            onChange={(event) => props.alElegir(opcion.valores.find(([v]) => String(v) === event.target.value)![0])}
          >
            {opcion.valores.map(([v, nombre]) => (
              <option key={String(v)} value={String(v)}>
                {nombre}
              </option>
            ))}
          </select>
        ) : (
          opcion.valores.map(([v, nombre]) => (
            <label key={String(v)}>
              <input type="radio" name={id} checked={valor === v} onChange={() => props.alElegir(v)} />
              {nombre}
            </label>
          ))
        )}
      </div>
      {sinElla && (
        <p id={`${id}-motivo`} className="motivo">
          {textos.sinNumerico}
        </p>
      )}
      <p id={`${id}-fabrica`} className="de-fabrica">
        {textos.deFabrica(nombreDe(opcion.fabrica))}
      </p>
    </fieldset>
  );
}

/** La ventana de opciones del análisis: cada cambio se aplica al momento. */
export function Opciones(props: {
  opciones: Options;
  hayNumerico: boolean;
  textos: Textos;
  alCambiar: (opciones: Options) => void;
  alCerrar: () => void;
}) {
  const t = props.textos.opciones;
  const cerrar = useRef<HTMLButtonElement>(null);
  const distintas = cambiadas(props.opciones, t.categorias, props.hayNumerico);
  return (
    <Dialogo titulo={t.titulo} clase="opciones" alCancelar={props.alCerrar}>
      <ConIndice nombre={t.indice} entradas={t.categorias.map(({ id, nombre }) => ({ id, nombre }))}>
        {t.categorias.map((categoria) => (
          <section key={categoria.id} data-parte={categoria.id} tabIndex={-1} aria-label={categoria.nombre}>
            <h3>{categoria.nombre}</h3>
            {categoria.opciones.map((opcion) => (
              <Una
                key={opcion.id}
                opcion={opcion}
                opciones={props.opciones}
                hayNumerico={props.hayNumerico}
                textos={t}
                alElegir={(valor) => props.alCambiar({ ...props.opciones, [opcion.id]: valor })}
              />
            ))}
          </section>
        ))}
      </ConIndice>
      <div className="botones">
        <button
          type="button"
          className="a-la-izquierda"
          disabled={distintas.length === 0}
          onClick={() => {
            // Apagado ya, se quedaría sin foco.
            cerrar.current?.focus();
            props.alCambiar(deFabrica(t.categorias));
          }}
        >
          {t.restaurar}
        </button>
        <button type="button" ref={cerrar} onClick={props.alCerrar}>
          {t.cerrar}
        </button>
      </div>
    </Dialogo>
  );
}
