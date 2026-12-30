import { useEffect, useId, useState, type MutableRefObject, type ReactNode } from "react";
import type { Checked, Draft, ProfileSheet, Profiles } from "../api.ts";
import type { Fila, Boton } from "../flujos.ts";
import { cambiado, conObjetivo, igualadas, iguales, pon, sinObjetivo } from "../perfil.ts";
import type { Textos } from "../textos/es.ts";
import { ConIndice } from "./ConIndice.tsx";
import { Dialogo } from "./Dialogo.tsx";

export interface OrdenesDePerfil {
  ficha: (id: string) => Promise<ProfileSheet | false>;
  mira: (id: string, draft: Draft) => Promise<Checked | false>;
  guarda: (id: string, draft: Draft) => Promise<boolean>;
  usa: (id: string) => Promise<boolean>;
  copia: (id: string, nombre: string) => Promise<string | false>;
  renombra: (id: string, nombre: string) => Promise<string | false>;
  restaura: (id: string) => Promise<boolean>;
  borra: (id: string) => Promise<boolean>;
}

/** La ventana «Perfil de esfuerzo»: a la izquierda, los perfiles; a la derecha, el elegido. */
export function Perfil(props: {
  perfiles: Profiles;
  textos: Textos["perfil"];
  grupos: { deFabrica: string; tuyos: string };
  ordenes: OrdenesDePerfil;
  pregunta: (titulo: string, mensaje: string, botones: Boton[], filas?: Fila[]) => Promise<string | null>;
  /** Se deja aquí cómo saber si se puede cerrar: pregunta si hay cambios. */
  salida: MutableRefObject<(() => Promise<boolean>) | null>;
  alCerrar: () => void;
}) {
  const t = props.textos;
  const { perfiles, ordenes } = props;
  const id = useId();
  const [ficha, setFicha] = useState<ProfileSheet | null>(null);
  const [escrito, setEscrito] = useState<Draft | null>(null);
  const [mirado, setMirado] = useState<Checked | null>(null);
  const [espejo, setEspejo] = useState(true);
  /** Se está escribiendo el nombre de una copia o el nuevo. */
  const [nombrando, setNombrando] = useState<null | { que: "copia" | "nombre"; nombre: string }>(null);

  const abre = async (cual: string) => {
    const nueva = await ordenes.ficha(cual);
    if (!nueva) return;
    setFicha(nueva);
    setEscrito(nueva.draft);
    setMirado(null);
    setNombrando(null);
    setEspejo(iguales(nueva.draft.values));
  };
  useEffect(() => void abre(perfiles.chosen), []);

  useEffect(() => {
    if (!ficha || !escrito) return;
    let vigente = true;
    void ordenes.mira(ficha.id, escrito).then((r) => vigente && r && setMirado(r));
    return () => {
      vigente = false;
    };
  }, [ficha?.id, escrito]);

  const sinGuardar = !!ficha && !!escrito && !ficha.factory && cambiado(ficha.draft, escrito);
  const vale = !mirado || Object.keys(mirado.errors).length === 0;

  const guarda = async () => {
    if (!ficha || !escrito || !(await ordenes.guarda(ficha.id, escrito))) return false;
    await abre(ficha.id);
    return true;
  };
  /** `false` si hay que quedarse. */
  const puedeSalir = async () => {
    if (!sinGuardar) return true;
    const cancelar = { id: "cancelar", texto: t.cancelar, foco: true };
    const descartar = { id: "descartar", texto: t.descartar };
    // Con algo que no vale no se puede guardar: lo primero es volver.
    const botones: Boton[] = vale ? [{ id: "guardar", texto: t.guardar }, descartar, cancelar] : [cancelar, descartar];
    const mensaje = vale ? t.sinGuardar(ficha!.name) : t.sinPoderGuardar(ficha!.name);
    const respuesta = await props.pregunta(t.sinGuardarTitulo, mensaje, botones);
    if (respuesta === "guardar") return guarda();
    if (respuesta === "descartar") setEscrito(ficha!.draft);
    return respuesta === "descartar";
  };
  props.salida.current = puedeSalir;
  useEffect(() => () => void (props.salida.current = null), []);

  const cierra = async () => {
    if (await puedeSalir()) props.alCerrar();
  };
  const elige = async (cual: string) => {
    if (cual !== ficha?.id && (await puedeSalir())) await abre(cual);
  };
  const confirma = async (titulo: string, mensaje: string, accion: string) =>
    (await props.pregunta(titulo, mensaje, [
      { id: "si", texto: accion },
      { id: "no", texto: t.cancelar, foco: true },
    ])) === "si";

  const entradas = [
    ...perfiles.factory.map((p) => ({ ...p, grupo: props.grupos.deFabrica })),
    ...perfiles.own.map((p) => ({ ...p, grupo: props.grupos.tuyos })),
  ].map((p) => ({ id: p.id, nombre: p.id === perfiles.chosen ? `${p.name} · ${t.enUso.toLowerCase()}` : p.name, grupo: p.grupo }));

  const casilla = (clave: string, nombre: string) => {
    const error = mirado?.errors[clave];
    return (
      <>
        <input
          type="text"
          inputMode="decimal"
          className="peso"
          aria-label={nombre}
          aria-invalid={error ? true : undefined}
          aria-describedby={error ? `${id}-${clave}` : undefined}
          readOnly={ficha!.factory}
          value={escrito!.values[clave] ?? ""}
          onChange={(event) => setEscrito(pon(escrito!, clave, event.target.value, espejo))}
        />
        {error && (
          <span id={`${id}-${clave}`} className="motivo">
            {error}
          </span>
        )}
      </>
    );
  };

  const porDedo = (antes: string) => (
    <table>
      <thead>
        <tr>
          <th scope="col">{t.dedo}</th>
          <th scope="col">{t.izquierdo}</th>
          <th scope="col">{t.derecho}</th>
        </tr>
      </thead>
      <tbody>
        {t.dedos.map((dedo, i) => {
          const letra = "PRMIT"[i]!;
          return (
            <tr key={dedo}>
              <th scope="row">{dedo}</th>
              <td>{casilla(`${antes}L${letra}`, `${dedo}, ${t.izquierdo}`)}</td>
              <td>{casilla(`${antes}R${letra}`, `${dedo}, ${t.derecho}`)}</td>
            </tr>
          );
        })}
      </tbody>
    </table>
  );

  const parte = (cual: keyof typeof t.partes, contenido: ReactNode) => (
    <section aria-label={t.partes[cual]}>
      <h4>{t.partes[cual]}</h4>
      <p className="explica">{t.explica[cual]}</p>
      {contenido}
    </section>
  );

  const acciones = ficha && escrito && (
    <div className="acciones">
      {!ficha.factory && (
        <>
          <button
            type="button"
            onClick={async () => {
              if (!(await confirma(t.restaurarTitulo, t.restaurarMensaje(ficha.name), t.restaurar))) return;
              if (await ordenes.restaura(ficha.id)) await abre(ficha.id);
            }}
          >
            {t.restaurar}
          </button>
          <button type="button" onClick={async () => (await puedeSalir()) && setNombrando({ que: "nombre", nombre: ficha.name })}>
            {t.renombrar}
          </button>
        </>
      )}
      <button type="button" onClick={async () => (await puedeSalir()) && setNombrando({ que: "copia", nombre: t.nombreDeCopia(ficha.name) })}>
        {t.copiar}
      </button>
      {!ficha.factory && (
        <button
          type="button"
          onClick={async () => {
            if (!(await confirma(t.borrarTitulo, t.borrarMensaje(ficha.name), t.borrar))) return;
            if (await ordenes.borra(ficha.id)) await abre("balanced");
          }}
        >
          {t.borrar}
        </button>
      )}
      <button type="button" disabled={ficha.id === perfiles.chosen} onClick={() => void ordenes.usa(ficha.id)}>
        {t.usar}
      </button>
    </div>
  );

  return (
    <Dialogo titulo={t.titulo} clase="perfil" alCancelar={() => void cierra()}>
      <ConIndice nombre={t.indice} entradas={entradas} eleccion={{ actual: ficha?.id ?? "", alElegir: (cual) => void elige(cual) }}>
        {ficha && escrito && (
          <>
            <h3>{ficha.name}</h3>
            <p className="explica">{ficha.about}</p>
            {ficha.factory && <p className="explica">{t.soloLectura}</p>}
            {acciones}
            {nombrando && (
              <form
                className="nombrar"
                onSubmit={async (event) => {
                  event.preventDefault();
                  const hecho = await (nombrando.que === "copia" ? ordenes.copia : ordenes.renombra)(ficha.id, nombrando.nombre);
                  if (hecho !== false) await abre(hecho);
                }}
              >
                <label>
                  {t.nombre}
                  <input autoFocus type="text" value={nombrando.nombre} onChange={(event) => setNombrando({ ...nombrando, nombre: event.target.value })} />
                </label>
                <button type="submit">{nombrando.que === "copia" ? t.crear : t.cambiarNombre}</button>
                <button type="button" onClick={() => setNombrando(null)}>
                  {t.cancelar}
                </button>
              </form>
            )}
            {parte(
              "formula",
              <>
                <div className="valores">
                  {ficha.formulas.map((formula) => (
                    <label key={formula.id}>
                      <input
                        type="radio"
                        name={`${id}-formula`}
                        disabled={ficha.factory}
                        checked={escrito.formula === formula.id}
                        onChange={() => setEscrito({ ...escrito, formula: formula.id })}
                      />
                      {formula.name}
                    </label>
                  ))}
                </div>
                {mirado && <p className="formula">{mirado.words}</p>}
                {mirado?.example && <p className="ejemplo">{mirado.example}</p>}
              </>,
            )}
            {parte(
              "dedos",
              <>
                <label className="casilla">
                  <input
                    type="checkbox"
                    checked={espejo}
                    disabled={ficha.factory}
                    onChange={(event) => {
                      setEspejo(event.target.checked);
                      if (event.target.checked) setEscrito(igualadas(escrito));
                    }}
                  />
                  {t.mismos}
                </label>
                {porDedo("")}
              </>,
            )}
            {parte(
              "movimientos",
              <div className="en-linea">
                {Object.entries(t.movimientos).map(([clave, nombre]) => (
                  <label key={clave}>
                    {nombre}
                    {casilla(clave, nombre)}
                  </label>
                ))}
              </div>,
            )}
            {parte(
              "parejas",
              <table>
                <thead>
                  <tr>
                    <th scope="col">{t.pareja}</th>
                    {Object.values(t.filas).map((fila) => (
                      <th scope="col" key={fila}>
                        {fila}
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {Object.entries(t.parejas).map(([tabla, nombre]) => (
                    <tr key={tabla}>
                      <th scope="row">{nombre}</th>
                      {Object.entries(t.filas).map(([celda, fila]) => (
                        <td key={celda}>{casilla(`${tabla}.${celda}`, `${nombre}, ${fila}`)}</td>
                      ))}
                    </tr>
                  ))}
                </tbody>
              </table>,
            )}
            {parte(
              "lsb",
              <div className="en-linea">
                <label>
                  {t.lsb}
                  {casilla("lsb", t.partes.lsb)}
                </label>
              </div>,
            )}
            {parte(
              "objetivo",
              <>
                <label className="casilla">
                  <input
                    type="checkbox"
                    disabled={ficha.factory}
                    checked={"target.LP" in escrito.values}
                    onChange={(event) => setEscrito((event.target.checked ? conObjetivo : sinObjetivo)(escrito))}
                  />
                  {t.conObjetivo}
                </label>
                {"target.LP" in escrito.values && porDedo("target.")}
                {mirado?.errors.target && <p className="motivo">{mirado.errors.target}</p>}
              </>,
            )}
          </>
        )}
      </ConIndice>
      <div className="botones">
        {ficha && !ficha.factory && (
          <>
            <p role="status" className="estado">
              {!sinGuardar ? "" : vale ? t.sinGuardarTitulo : t.noVale}
            </p>
            <button type="button" className="principal" disabled={!sinGuardar || !vale} onClick={() => void guarda()}>
              {t.guardar}
            </button>
          </>
        )}
        <button type="button" onClick={() => void cierra()}>
          {t.cerrar}
        </button>
      </div>
    </Dialogo>
  );
}
