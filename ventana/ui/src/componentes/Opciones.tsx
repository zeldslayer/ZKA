import { useId, useRef } from "react";
import type { Options, ProfileChoice, Profiles } from "../api.ts";
import { apagada, cambiadas, deFabrica, PERFIL_DE_FABRICA as DE_FABRICA, valorALaVista, type Opcion } from "../opciones.ts";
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

/** El perfil de esfuerzo: los de fábrica y los propios, y de dónde sale. */
function Esfuerzo(props: { perfiles: Profiles; textos: Textos["opciones"]; alElegir: (id: string) => void; alVer: () => void }) {
  const t = props.textos.esfuerzo;
  const id = useId();
  const { chosen, factory, own, about, damaged } = props.perfiles;
  const grupo = (nombre: string, perfiles: ProfileChoice[]) =>
    perfiles.length > 0 && (
      <optgroup label={nombre}>
        {perfiles.map((perfil) => (
          <option key={perfil.id} value={perfil.id}>
            {perfil.name}
          </option>
        ))}
      </optgroup>
    );
  return (
    <fieldset aria-describedby={`${id}-explica ${id}-fabrica`}>
      <legend>
        {t.perfil}
        {chosen !== DE_FABRICA && " "}
        {chosen !== DE_FABRICA && <span className="cambiada">{props.textos.cambiada}</span>}
      </legend>
      <p id={`${id}-explica`} className="explica">
        {about}
      </p>
      <div className="valores">
        <select aria-label={t.perfil} value={chosen} onChange={(event) => props.alElegir(event.target.value)}>
          {grupo(t.deFabrica, factory)}
          {grupo(t.tuyos, own)}
        </select>
      </div>
      <button type="button" onClick={props.alVer}>
        {t.ver}
      </button>
      {damaged.map((aviso) => (
        <p key={aviso} className="motivo">
          {aviso}
        </p>
      ))}
      <p id={`${id}-fabrica`} className="de-fabrica">
        {props.textos.deFabrica(factory.find((perfil) => perfil.id === DE_FABRICA)?.name ?? "")}
      </p>
    </fieldset>
  );
}

/** La ventana de opciones del análisis: cada cambio se aplica al momento. */
export function Opciones(props: {
  opciones: Options;
  hayNumerico: boolean;
  textos: Textos;
  perfiles: Profiles | null;
  alCambiar: (opciones: Options) => void;
  alPerfil: (id: string) => void;
  alVerPerfiles: () => void;
  alCerrar: () => void;
  /** Lo que ha pasado con el perfil en uso, que se dice al pie. */
  dicho: string;
}) {
  const t = props.textos.opciones;
  const cerrar = useRef<HTMLButtonElement>(null);
  const distintas = cambiadas(props.opciones, t.categorias, props.hayNumerico);
  const otroPerfil = props.perfiles !== null && props.perfiles.chosen !== DE_FABRICA;
  const entradas = [...t.categorias.map(({ id, nombre }) => ({ id, nombre })), { id: "esfuerzo", nombre: t.esfuerzo.nombre }];
  return (
    <Dialogo titulo={t.titulo} clase="opciones" alCancelar={props.alCerrar}>
      <ConIndice nombre={t.indice} entradas={entradas}>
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
        <section data-parte="esfuerzo" tabIndex={-1} aria-label={t.esfuerzo.nombre}>
          <h3>{t.esfuerzo.nombre}</h3>
          {props.perfiles && <Esfuerzo perfiles={props.perfiles} textos={t} alElegir={props.alPerfil} alVer={props.alVerPerfiles} />}
        </section>
      </ConIndice>
      <p role="status" className="dicho">
        {props.dicho}
      </p>
      <div className="botones">
        <button
          type="button"
          className="a-la-izquierda"
          disabled={distintas.length === 0 && !otroPerfil}
          onClick={() => {
            // Apagado ya, se quedaría sin foco.
            cerrar.current?.focus();
            props.alCambiar(deFabrica(t.categorias));
            if (otroPerfil) props.alPerfil(DE_FABRICA);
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
