import { useEffect, useId, useRef, type KeyboardEvent } from "react";
import type { Edit, FingerView, KeyDetail, Level, LevelDetail, LegendKind } from "../api.ts";
import { clave, type Borrador, type Borradores, type Debajo, type Sitio } from "../borradores.ts";
import type { Dedo } from "../colores.ts";
import { casillasDeReposo, notaDeNivel } from "../rotulos.ts";
import type { Textos } from "../textos/es.ts";

const PREDEFINIDAS = ["Shift", "AltGr", "Caps", "Enter"] as const;

function Nivel(props: {
  detalle: LevelDetail;
  sitio: Sitio;
  borradores: Borradores;
  aLaVista: boolean;
  textos: Textos;
  /** Aplica lo pendiente de este nivel. */
  alAplicar: () => void;
  alSalir: () => void;
}) {
  const { detalle, textos, borradores, sitio } = props;
  const t = textos.panel;
  const nombre = textos.niveles[detalle.level];
  const nota = useId();
  const caja = useRef<HTMLFieldSetElement>(null);
  const cual = clave(sitio);
  const borrador: Borrador | undefined = borradores.de(cual);
  const debajo: Debajo = { clase: detalle.kind, valor: detalle.value ?? "" };
  const clase = borrador?.clase ?? debajo.clase;
  const valor = borrador?.valor ?? debajo.valor;

  // Si cambia lo de debajo, lo escrito sobre ello se descarta.
  useEffect(() => borradores.comprueba(sitio, debajo), [cual, debajo.clase, debajo.valor]);

  // Tras elegir una clase a la que le falta algo, el foco va a su campo.
  const enfocar = useRef(false);
  useEffect(() => {
    if (!enfocar.current) return;
    enfocar.current = false;
    requestAnimationFrame(() =>
      (caja.current?.querySelector<HTMLElement>("input.valor") ?? caja.current?.querySelector<HTMLElement>("select.valor"))?.focus(),
    );
  });
  const pideFoco = () => {
    enfocar.current = true;
  };

  // Al salir del campo se aplica lo que se pueda; lo que falte espera.
  const desenfoca = () => {
    const ahora = borradores.de(cual);
    if (ahora && !ahora.error && borradores.completo(cual)) props.alAplicar();
  };
  const escape = (event: KeyboardEvent) => {
    if (event.key !== "Escape") return;
    event.preventDefault();
    borradores.deja(cual);
    props.alSalir();
  };
  const tecla = (event: KeyboardEvent) => {
    if (event.key !== "Enter") return;
    event.preventDefault();
    props.alAplicar();
  };
  const fija = PREDEFINIDAS.find((f) => f === valor);
  const origen = borrador ? null : notaDeNivel(detalle, t);

  return (
    <fieldset ref={caja} data-nivel={detalle.level} className={`nivel ${props.aLaVista ? "a-la-vista" : ""}`} onKeyDown={escape}>
      <legend>{nombre}</legend>
      <select
        aria-label={t.clase(nombre)}
        value={clase}
        onChange={(event) => {
          const nueva = event.target.value as LegendKind;
          void borradores.elige(sitio, debajo, nueva);
          // Lo que se haya enviado se vuelve a pedir; lo que falte, se escribe.
          if (borradores.completo(cual)) props.alAplicar();
          else pideFoco();
        }}
      >
        {(["text", "dead", "function", "label", "empty"] as const).map((c) => (
          <option key={c} value={c}>
            {t.clases[c]}
          </option>
        ))}
      </select>
      {clase === "function" && (
        <select
          className="valor"
          aria-label={t.valor(nombre)}
          value={fija ?? (valor !== "" || borrador?.deCapa ? "capa" : "")}
          onChange={(event) => {
            const elegida = event.target.value;
            if (elegida === "capa") {
              borradores.otraCapa(sitio, debajo);
              pideFoco();
            } else {
              void borradores.funcion(sitio, debajo, elegida);
              props.alAplicar();
            }
          }}
        >
          <option value="" disabled>
            {t.elegirFuncion}
          </option>
          {PREDEFINIDAS.map((f) => (
            <option key={f} value={f}>
              {t.funciones[f]}
            </option>
          ))}
          <option value="capa">{t.funciones.capa}</option>
        </select>
      )}
      {(clase !== "function" || (!fija && (valor !== "" || borrador?.deCapa))) && (
        <input
          className={`valor ${!borrador && (detalle.origin === "implicit" || detalle.kind === "label") ? "implicita" : ""}`}
          aria-label={clase === "function" ? t.nombreCapa : t.valor(nombre)}
          aria-invalid={borrador?.error !== undefined}
          aria-describedby={nota}
          placeholder={clase === "function" ? t.nombreCapa : ""}
          autoComplete="off"
          spellCheck={false}
          value={valor}
          onChange={(event) => borradores.teclea(sitio, debajo, event.target.value)}
          onFocus={(event) => event.target.select()}
          // Sin esto, soltar el ratón deshace la selección recién hecha.
          onMouseUp={(event) => event.preventDefault()}
          onKeyDown={tecla}
          onBlur={desenfoca}
        />
      )}
      <p id={nota} className={borrador?.error ? "nota error" : "nota"} role={borrador?.error ? "alert" : undefined}>
        {borrador?.error ?? (borrador ? t.pendiente : origen)}
      </p>
    </fieldset>
  );
}

export function Panel(props: {
  detalle: KeyDetail | null;
  dedos: FingerView[];
  nivel: Level;
  capa: string | null;
  borradores: Borradores;
  esperando: boolean;
  textos: Textos;
  alAplicar: (sitio: Sitio) => void;
  alDedo: (edit: Edit) => void;
  alIntercambiarCon: () => void;
  alSalir: () => void;
}) {
  const { detalle, textos } = props;
  const t = textos.panel;
  const frase = useId();
  if (!detalle) {
    return (
      <section className="panel vacio" aria-label={t.nombre}>
        <p>{t.ninguna}</p>
      </section>
    );
  }
  const dedo = detalle.finger?.code ?? null;
  const esPulgar = dedo === "LT" || dedo === "RT";
  const reposos = casillasDeReposo(dedo, detalle.shared_thumb, detalle.rests);
  const da = (finger: Dedo | null, rest: boolean, shared: boolean) =>
    props.alDedo({ set_finger: { key: detalle.id, finger, rest, shared } });

  return (
    <section className="panel" aria-label={t.nombre}>
      <div className="cabecera">
        <h2>{t.titulo(detalle.id)}</h2>
        <button type="button" aria-pressed={props.esperando} onClick={props.alIntercambiarCon}>
          {props.esperando ? t.cancelarIntercambio : t.intercambiar}
        </button>
        <label>
          {t.dedo}{" "}
          <select
            value={dedo ?? ""}
            onChange={(event) => {
              const nuevo = (event.target.value || null) as Dedo | null;
              da(nuevo, false, detalle.shared_thumb && (nuevo === "LT" || nuevo === "RT"));
            }}
          >
            <option value="">{t.sinDedo}</option>
            {props.dedos.map((d) => (
              <option key={d.code} value={d.code}>
                {d.name}
              </option>
            ))}
          </select>
        </label>
        {reposos.length > 1 && <span aria-hidden="true">{t.reposan}</span>}
        {reposos.map(({ de, reposa, fija, apagada }) => {
          const ayuda = `${frase}-${de ?? ""}`;
          return (
            // La ayuda va fuera de la etiqueta, que no es parte del nombre. La
            // casilla no cambia de sitio al marcarse: conserva el foco.
            <span key={de ?? ""} className={reposos.length === 1 ? "con-frase sola" : "con-frase"}>
              <label title={fija ? undefined : t.reposoAyuda}>
                <input
                  type="checkbox"
                  checked={reposa}
                  disabled={apagada}
                  aria-disabled={fija || undefined}
                  aria-describedby={fija ? ayuda : undefined}
                  aria-label={reposos.length === 1 ? undefined : de === "LT" ? t.reposaIzquierdo : t.reposaDerecho}
                  onChange={() => !fija && de && props.alDedo({ set_rest: { key: detalle.id, finger: de } })}
                />
                {reposos.length === 1 ? t.reposo : de === "LT" ? t.izquierdo : t.derecho}
              </label>
              {fija && (
                <span className="frase" role="tooltip" id={ayuda}>
                  {t.reposoFijo}
                </span>
              )}
            </span>
          );
        })}
        {(esPulgar || detalle.shared_thumb) && (
          <label>
            <input type="checkbox" checked={detalle.shared_thumb} onChange={(event) => da(dedo, false, event.target.checked)} />
            {t.compartida}
          </label>
        )}
      </div>
      <div className="niveles">
        {detalle.levels.map((nivel) => {
          const sitio = { tecla: detalle.id, capa: props.capa, nivel: nivel.level };
          return (
            <Nivel
              key={clave(sitio)}
              detalle={nivel}
              sitio={sitio}
              borradores={props.borradores}
              aLaVista={nivel.level === props.nivel}
              textos={textos}
              alAplicar={() => props.alAplicar(sitio)}
              alSalir={props.alSalir}
            />
          );
        })}
      </div>
      {detalle.repeated.length > 0 && (
        <p className="repetidos">
          <strong>{t.repetidos}.</strong> {detalle.repeated.join(" ")}
        </p>
      )}
    </section>
  );
}
