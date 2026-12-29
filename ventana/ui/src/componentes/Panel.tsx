import { useId, type KeyboardEvent } from "react";
import type { Edit, FingerView, Fn, KeyDetail, Level, LevelDetail, LegendKind } from "../api.ts";
import type { Dedo } from "../colores.ts";
import type { Textos } from "../textos/es.ts";

/** Lo escrito y aún no aplicado; se conserva si se rechaza. */
export interface Borrador {
  clase: LegendKind;
  valor: string;
  error?: string;
}

const PREDEFINIDAS = ["Shift", "AltGr", "Caps", "Enter"] as const;

function cambio(key: string, layer: string | null, level: Level, borrador: Borrador): Edit {
  const slot = { key, layer, level };
  const valor = borrador.valor;
  switch (borrador.clase) {
    case "text":
      return { set_text: { ...slot, text: valor } };
    case "dead":
      return { set_dead: { ...slot, mark: valor } };
    case "label":
      return { set_label: { ...slot, label: valor } };
    case "function": {
      const fija = PREDEFINIDAS.find((nombre) => nombre === valor);
      return { set_function: { ...slot, function: fija ? (fija.toLowerCase() as Fn) : { layer: valor } } };
    }
    case "empty":
      return { clear: slot };
  }
}

function Nivel(props: {
  detalle: LevelDetail;
  borrador: Borrador | undefined;
  aLaVista: boolean;
  textos: Textos;
  alEscribir: (borrador: Borrador | null) => void;
  alAplicar: (borrador: Borrador) => void;
  alSalir: () => void;
}) {
  const { detalle, borrador, textos } = props;
  const t = textos.panel;
  const nombre = textos.niveles[detalle.level];
  const nota = useId();
  const clase = borrador?.clase ?? detalle.kind;
  const valor = borrador?.valor ?? detalle.value ?? "";
  const igual = (b: Borrador) => b.clase === detalle.kind && b.valor === (detalle.value ?? "");
  const escribe = (b: Borrador) => props.alEscribir(igual(b) ? null : b);
  const aplica = () => {
    if (!borrador || borrador.error) return;
    const escrito = borrador.clase === "function" ? borrador.valor.trim() : borrador.valor;
    if (escrito !== "") props.alAplicar(borrador);
  };
  const tecla = (event: KeyboardEvent) => {
    if (event.key === "Enter") {
      event.preventDefault();
      if (borrador) props.alAplicar(borrador);
    } else if (event.key === "Escape") {
      event.preventDefault();
      props.alEscribir(null);
      props.alSalir();
    }
  };
  const fija = PREDEFINIDAS.find((f) => f === valor);
  const origen = borrador
    ? null
    : detalle.origin === "implicit"
      ? t.implicita
      : detalle.origin === "silenced"
        ? t.anulada
        : detalle.kind === "text" && detalle.value === " "
          ? t.espacio
          : null;

  return (
    <fieldset className={`nivel ${props.aLaVista ? "a-la-vista" : ""}`}>
      <legend>{nombre}</legend>
      <select
        aria-label={t.clase(nombre)}
        value={clase}
        onChange={(event) => {
          const nueva = event.target.value as LegendKind;
          if (nueva === "empty") props.alAplicar({ clase: "empty", valor: "" });
          else escribe({ clase: nueva, valor: nueva === "function" ? "" : valor });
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
          value={fija ?? (valor === "" ? "" : "capa")}
          onKeyDown={(event) => event.key === "Escape" && tecla(event)}
          onChange={(event) => {
            const elegida = event.target.value;
            if (elegida === "capa") escribe({ clase: "function", valor: " " });
            else props.alAplicar({ clase: "function", valor: elegida });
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
      {(clase !== "function" || (!fija && valor !== "")) && (
        <input
          className={`valor ${!borrador && detalle.origin === "implicit" ? "implicita" : ""}`}
          aria-label={clase === "function" ? t.nombreCapa : t.valor(nombre)}
          aria-invalid={borrador?.error !== undefined}
          aria-describedby={nota}
          placeholder={clase === "function" ? t.nombreCapa : ""}
          autoComplete="off"
          spellCheck={false}
          value={clase === "function" ? valor.trimStart() : valor}
          onChange={(event) => {
            const escrito = event.target.value;
            // Un espacio marca que falta el nombre de la capa.
            escribe({ clase: clase === "empty" ? "text" : clase, valor: clase === "function" ? escrito || " " : escrito });
          }}
          onFocus={(event) => event.target.select()}
          // Sin esto, soltar el ratón deshace la selección recién hecha.
          onMouseUp={(event) => event.preventDefault()}
          onKeyDown={tecla}
          onBlur={aplica}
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
  borradores: Record<string, Borrador>;
  esperando: boolean;
  textos: Textos;
  alBorrador: (clave: string, borrador: Borrador | null) => void;
  alAplicar: (edit: Edit, clave: string, borrador: Borrador) => void;
  alDedo: (edit: Edit) => void;
  alIntercambiarCon: () => void;
  alSalir: () => void;
}) {
  const { detalle, textos } = props;
  const t = textos.panel;
  if (!detalle) {
    return (
      <section className="panel vacio" aria-label={t.nombre}>
        <p>{t.ninguna}</p>
      </section>
    );
  }
  const dedo = detalle.finger?.code ?? null;
  const esPulgar = dedo === "LT" || dedo === "RT";
  const reposa = dedo !== null && detalle.rests.includes(dedo);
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
        <label title={t.reposoAyuda}>
          <input type="checkbox" checked={reposa} disabled={dedo === null || reposa} onChange={() => da(dedo, true, detalle.shared_thumb)} />
          {t.reposo}
        </label>
        {(esPulgar || detalle.shared_thumb) && (
          <label>
            <input type="checkbox" checked={detalle.shared_thumb} onChange={(event) => da(dedo, false, event.target.checked)} />
            {t.compartida}
          </label>
        )}
      </div>
      <div className="niveles">
        {detalle.levels.map((nivel) => {
          const clave = `${detalle.id}|${props.capa ?? ""}|${nivel.level}`;
          return (
            <Nivel
              key={clave}
              detalle={nivel}
              borrador={props.borradores[clave]}
              aLaVista={nivel.level === props.nivel}
              textos={textos}
              alEscribir={(borrador) => props.alBorrador(clave, borrador)}
              alAplicar={(borrador) =>
                props.alAplicar(cambio(detalle.id, props.capa, nivel.level, { ...borrador, valor: borrador.clase === "function" ? borrador.valor.trim() : borrador.valor }), clave, borrador)
              }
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
