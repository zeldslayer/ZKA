import type { Target } from "../api.ts";
import { anade, entendido, falta, FAMILIAS, nombrado, type Destino, type Formulario, type Importador, type Unidad } from "../importacion.ts";
import { avanceEscrito } from "../rotulos.ts";
import type { Textos } from "../textos/es.ts";
import { Dialogo } from "./Dialogo.tsx";
import { claveDe } from "./Estadistica.tsx";

export function Importar(props: {
  importador: Importador;
  /** El nombre del proyecto abierto, si lo hay, y sus corpus. */
  abierto: string | null;
  corpus: Target[];
  textos: Textos;
  alElegirArchivos: (carpeta: boolean) => void;
  alElegirProyecto: (existente: boolean) => void;
}) {
  const { importador, textos, abierto, corpus } = props;
  const t = textos.importar;
  const { form, error, enviando } = importador.estado();
  const pon = (cambio: Partial<Formulario>) => importador.pon(cambio);
  const faltan = falta(form);
  const delCorpus = anade(form);
  const anadibles = form.destino === "open" ? corpus : form.destino === "existing" ? form.corporaExistente : [];

  const radio = <V extends string>(nombre: string, valor: V, actual: V | null, alElegir: () => void, texto: string) => (
    <label className="opcion">
      <input type="radio" name={nombre} checked={actual === valor} onChange={alElegir} />
      {texto}
    </label>
  );
  /** Debajo de «quitar» y de «cortar», lo que se ha entendido. */
  const reglas = (escrito: string, hara: (cuales: string) => string) => {
    const { grafemas, mal } = entendido(escrito);
    if (mal !== null) return <p className="error" role="alert">{t.codigoMal(mal)}</p>;
    if (grafemas.length === 0) return <p className="nota">{t.comoEscribir}</p>;
    return <p className="nota">{hara(grafemas.map((g) => nombrado(g, t.coma)).join(", "))}</p>;
  };
  const elegirProyecto = (existente: boolean, nombre: string | null) => (
    <span className="eleccion">
      <button type="button" onClick={() => props.alElegirProyecto(existente)}>
        {t.elegirArchivo}
      </button>
      <span>{nombre}</span>
    </span>
  );

  return (
    <Dialogo titulo={t.titulo} clase="importar" alCancelar={importador.cierra}>
      <div className="formulario">
        {error && (
          <p className="error" role="alert">
            {error}
          </p>
        )}
        <fieldset>
          <legend>{t.proyecto}</legend>
          {abierto && radio<Destino>("destino", "open", form.destino, () => pon({ destino: "open" }), t.elAbierto(abierto))}
          <div className="linea">
            {radio<Destino>("destino", "new", form.destino, () => pon({ destino: "new" }), t.nuevo)}
            {form.destino === "new" && elegirProyecto(false, form.archivoNuevo?.nombre ?? null)}
          </div>
          <div className="linea">
            {radio<Destino>("destino", "existing", form.destino, () => pon({ destino: "existing" }), t.otro)}
            {form.destino === "existing" && elegirProyecto(true, form.archivoExistente?.nombre ?? null)}
          </div>
        </fieldset>
        <fieldset>
          <legend>{t.textos}</legend>
          <div className="linea">
            <button type="button" onClick={() => props.alElegirArchivos(false)}>
              {t.archivos}
            </button>
            <button type="button" onClick={() => props.alElegirArchivos(true)}>
              {t.carpeta}
            </button>
          </div>
          <p className="nota">{form.fuentes ? t.elegido(form.fuentes) : t.nadaElegido}</p>
        </fieldset>
        <fieldset>
          <legend>{t.corpus}</legend>
          <div className="linea">
            {radio("corpus", "new", delCorpus ? "add" : "new", () => pon({ corpus: "new" }), t.corpusNuevo)}
            {!delCorpus && (
              <label className="eleccion">
                {t.nombre}
                <input type="text" value={form.nombre} autoComplete="off" spellCheck={false} onChange={(e) => pon({ nombre: e.target.value })} />
              </label>
            )}
          </div>
          {anadibles.length > 0 && (
            <div className="linea">
              {radio("corpus", "add", delCorpus ? "add" : "new", () => pon({ corpus: "add" }), t.anadir)}
              {delCorpus && (
                <select
                  aria-label={t.anadirA}
                  value={form.anadirA ? claveDe(form.anadirA) : ""}
                  onChange={(e) => pon({ anadirA: anadibles.find((c) => claveDe(c) === e.target.value) ?? null })}
                >
                  <option value="" disabled>
                    {t.anadirA}
                  </option>
                  {anadibles.map((c) => (
                    <option key={claveDe(c)} value={claveDe(c)}>
                      {c.label}
                    </option>
                  ))}
                </select>
              )}
            </div>
          )}
        </fieldset>
        <fieldset>
          <legend>{t.documento}</legend>
          <p className="nota">{t.paraQue}</p>
          {radio<Unidad>("unidad", "file", form.unidad, () => pon({ unidad: "file" }), t.porArchivo)}
          {radio<Unidad>("unidad", "line", form.unidad, () => pon({ unidad: "line" }), t.porLinea)}
        </fieldset>
        <details>
          <summary>{t.avanzado}</summary>
          <label className="linea">
            {t.codificacion}
            <select value={form.codificacion} onChange={(e) => pon({ codificacion: e.target.value as Formulario["codificacion"] })}>
              {(["auto", "utf-8", "utf-16le", "utf-16be", "windows-1252"] as const).map((c) => (
                <option key={c} value={c}>
                  {t.codificaciones[c]}
                </option>
              ))}
            </select>
          </label>
          <label className="opcion">
            <input type="checkbox" checked={form.sustituir} onChange={(e) => pon({ sustituir: e.target.checked })} />
            {t.sustituir}
          </label>
          {delCorpus ? (
            <p className="nota">{t.reglasDelCorpus}</p>
          ) : (
            <>
              <fieldset className="linea">
                <legend>{t.familias}</legend>
                {FAMILIAS.map((f) => (
                  <label key={f} className="opcion">
                    <input
                      type="checkbox"
                      checked={form.familias.includes(f)}
                      onChange={(e) => pon({ familias: FAMILIAS.filter((x) => (x === f ? e.target.checked : form.familias.includes(x))) })}
                    />
                    {textos.estadistica.nombreDeFamilia(f)}
                  </label>
                ))}
              </fieldset>
              <label className="linea">
                {t.quitar}
                <input type="text" value={form.quitar} autoComplete="off" spellCheck={false} onChange={(e) => pon({ quitar: e.target.value })} />
              </label>
              {reglas(form.quitar, t.seQuitaran)}
              <label className="linea">
                {t.cortar}
                <input type="text" value={form.cortar} autoComplete="off" spellCheck={false} onChange={(e) => pon({ cortar: e.target.value })} />
              </label>
              {reglas(form.cortar, t.seCortara)}
              <label className="linea">
                {t.particiones}
                <input type="text" inputMode="numeric" value={form.particiones} placeholder={t.deSiempre} onChange={(e) => pon({ particiones: e.target.value })} />
              </label>
              <label className="opcion">
                <input type="checkbox" checked={form.huellas} onChange={(e) => pon({ huellas: e.target.checked })} />
                {t.huellas}
              </label>
            </>
          )}
        </details>
      </div>
      <p className="nota falta">{faltan.length > 0 ? t.falta(faltan.map((f) => t.faltas[f])) : ""}</p>
      <div className="botones">
        <button type="button" onClick={importador.cierra}>
          {textos.dialogo.cancelar}
        </button>
        <button type="button" className="principal" disabled={faltan.length > 0 || enviando || importador.enMarcha()} onClick={() => void importador.envia()}>
          {t.importar}
        </button>
      </div>
    </Dialogo>
  );
}

/** Cómo va la importación, sin tapar nada. */
/** Ocupa desde el principio lo que ocupará al acabar: la barra no se mueve. */
function Leyendo({ leido, total, textos }: { leido: number; total: number; textos: Textos["importar"] }) {
  if (!total) return textos.leyendo("", null);
  const { leido: van, total: todo } = avanceEscrito(leido, total);
  return (
    <span className="leyendo">
      <span aria-hidden="true">{textos.leyendo(todo, todo)}</span>
      <span>{textos.leyendo(van, todo)}</span>
    </span>
  );
}

export function Franja(props: { importador: Importador; textos: Textos; alCancelar: () => void; alCorregir: () => void }) {
  const t = props.textos.importar;
  const { avance } = props.importador.estado();
  if (!avance || avance.state === "idle" || avance.state === "done") return null;
  const enMarcha = props.importador.enMarcha();
  return (
    <div className={avance.state === "failed" ? "franja-importar fallo" : "franja-importar"}>
      <p role="status">
        {avance.state === "reading" && <Leyendo leido={avance.read} total={avance.total} textos={t} />}
        {avance.state === "writing" && t.guardando}
        {avance.state === "cancelled" && t.cancelada}
        {avance.state === "failed" && t.fallo(avance.message ?? "")}
      </p>
      {avance.state === "reading" && <progress aria-label={t.progreso} max={avance.total || 1} value={avance.total ? avance.read : 0} />}
      {enMarcha ? (
        <button type="button" onClick={props.alCancelar}>
          {t.cancelar}
        </button>
      ) : (
        <>
          <button type="button" onClick={props.alCorregir}>
            {avance.state === "failed" ? t.corregir : t.repetir}
          </button>
          <button type="button" className="icono" aria-label={props.textos.avisos.cerrar} onClick={props.importador.olvidaAvance}>
            ×
          </button>
        </>
      )}
    </div>
  );
}
