import { useEffect, useId, useRef, useState, type MutableRefObject, type ReactNode } from "react";
import type { Checked, Draft, ProfileSheet, Profiles } from "../api.ts";
import type { Fila, Boton } from "../flujos.ts";
import { cambiado, conElObjetivoDe, conObjetivo, editable, focoTras, guardaSinPisar, igualadas, iguales, pon, sinObjetivo } from "../perfil.ts";
import type { Textos } from "../textos/es.ts";
import { ConIndice } from "./ConIndice.tsx";
import { Dialogo } from "./Dialogo.tsx";

/** Lo que se pide a Rust; lo que no se hace, se rechaza con su motivo. */
export interface OrdenesDePerfil {
  ficha: (id: string) => Promise<ProfileSheet>;
  mira: (id: string, draft: Draft) => Promise<Checked | false>;
  /** Con `visto`, no pisa lo que haya cambiado desde que se vio. */
  guarda: (id: string, draft: Draft, visto: Draft | null) => Promise<unknown>;
  usa: (id: string) => Promise<unknown>;
  copia: (id: string, nombre: string) => Promise<string>;
  renombra: (id: string, nombre: string) => Promise<string>;
  restaura: (id: string) => Promise<unknown>;
  /** Lo que hay que decir después. */
  borra: (id: string) => Promise<string>;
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
  /** Lo que haya que decir aquí dentro. */
  dicho: string;
  vueltas: number;
  motivo: (error: unknown) => string;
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
  /** Lo que no se ha podido hacer: junto al nombre o al pie. */
  const [fallo, setFallo] = useState<null | { donde: "nombre" | "pie"; texto: string }>(null);
  const [aviso, setAviso] = useState("");
  const [enfoca, setEnfoca] = useState<ReturnType<typeof focoTras> | null>(null);
  const titulo = useRef<HTMLHeadingElement>(null);
  const cerrar = useRef<HTMLButtonElement>(null);

  useEffect(() => setAviso(props.dicho), [props.dicho]);
  useEffect(() => {
    if (!enfoca) return;
    if (enfoca === "titulo") titulo.current?.focus();
    else if (enfoca === "cerrar") cerrar.current?.focus();
    else cerrar.current?.closest("dialog")?.querySelector<HTMLElement>("nav button[aria-current]")?.focus();
    setEnfoca(null);
  }, [enfoca]);

  /** Hace algo y, si no se puede, lo dice donde toca. */
  const intenta = async <T,>(orden: () => Promise<T>, donde: "nombre" | "pie" = "pie"): Promise<{ hecho: T } | null> => {
    setFallo(null);
    setAviso("");
    try {
      return { hecho: await orden() };
    } catch (error) {
      setFallo({ donde, texto: props.motivo(error) });
      return null;
    }
  };

  const muestra = (nueva: ProfileSheet) => {
    setFicha(nueva);
    setEscrito(nueva.draft);
    setMirado(null);
    setNombrando(null);
    setEspejo(iguales(nueva.draft.values));
  };
  const abre = async (cual: string) => {
    try {
      const nueva = await ordenes.ficha(cual);
      muestra(nueva);
      return nueva;
    } catch (error) {
      setFallo({ donde: "pie", texto: props.motivo(error) });
      return null;
    }
  };
  // Nunca vacía: si el que se pide ya no está, el de fábrica.
  const abreAlguno = async (cual: string) => (await abre(cual)) ?? (await abre("balanced"));
  useEffect(() => void abreAlguno(perfiles.chosen), []);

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

  // Al volver a la ventana, lo que se ve es lo del archivo, si no hay nada a medias.
  useEffect(() => {
    if (!props.vueltas || !ficha || sinGuardar || nombrando) return;
    void ordenes.ficha(ficha.id).then(
      (nueva) => JSON.stringify(nueva) !== JSON.stringify(ficha) && muestra(nueva),
      () => abreAlguno(perfiles.chosen),
    );
  }, [props.vueltas]);

  const guarda = async () => {
    if (!ficha || !escrito) return false;
    const guardado = await intenta(() =>
      guardaSinPisar({
        guarda: (pisando) => ordenes.guarda(ficha.id, escrito, pisando ? null : ficha.draft),
        pregunta: (mensaje) =>
          props.pregunta(t.cambiadoTitulo, mensaje, [
            { id: "recargar", texto: t.recargar },
            { id: "pisar", texto: t.pisar },
            { id: "cancelar", texto: t.cancelar, foco: true },
          ]),
        recarga: () => abre(ficha.id),
      }),
    );
    if (!guardado?.hecho) return false;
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

  const puedeEditar = !!ficha && editable(ficha.factory, nombrando !== null);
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
          readOnly={!puedeEditar}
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
            disabled={nombrando !== null}
            onClick={async () => {
              if (!(await confirma(t.restaurarTitulo, t.restaurarMensaje(ficha.name), t.restaurar))) return;
              // La carga objetivo que se ve se queda, guardada o no.
              const visto = escrito;
              if (!(await intenta(() => ordenes.restaura(ficha.id)))) return;
              const nueva = await abre(ficha.id);
              if (!nueva) return;
              const queda = conElObjetivoDe(nueva.draft, visto);
              setEscrito(queda);
              setEspejo(iguales(queda.values));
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
            const borrado = await intenta(() => ordenes.borra(ficha.id));
            if (!borrado) return;
            await abre("balanced");
            setAviso(borrado.hecho);
            setEnfoca(focoTras("borrar"));
          }}
        >
          {t.borrar}
        </button>
      )}
      <button type="button" disabled={ficha.id === perfiles.chosen} onClick={async () => {
          if (await intenta(() => ordenes.usa(ficha.id))) setEnfoca(focoTras("usar"));
        }}
      >
        {t.usar}
      </button>
    </div>
  );

  return (
    <Dialogo titulo={t.titulo} clase="perfil" alCancelar={() => void cierra()}>
      <ConIndice nombre={t.indice} entradas={entradas} eleccion={{ actual: ficha?.id ?? "", alElegir: (cual) => void elige(cual) }}>
        {ficha && escrito && (
          <>
            <h3 ref={titulo} tabIndex={-1}>
              {ficha.name}
            </h3>
            <p className="explica">{ficha.about}</p>
            {ficha.factory && <p className="explica">{t.soloLectura}</p>}
            {acciones}
            {nombrando && (
              <form
                className="nombrar"
                onSubmit={async (event) => {
                  event.preventDefault();
                  // También aquí: lo que haya sin guardar no se pierde sin decirlo.
                  if (!(await puedeSalir())) return;
                  const orden = nombrando.que === "copia" ? "copiar" : "renombrar";
                  const con = nombrando.que === "copia" ? ordenes.copia : ordenes.renombra;
                  const hecho = await intenta(() => con(ficha.id, nombrando.nombre), "nombre");
                  if (!hecho) return;
                  await abre(hecho.hecho);
                  setEnfoca(focoTras(orden));
                }}
              >
                <label>
                  {t.nombre}
                  <input
                    autoFocus
                    type="text"
                    value={nombrando.nombre}
                    aria-invalid={fallo?.donde === "nombre" || undefined}
                    aria-describedby={fallo?.donde === "nombre" ? `${id}-nombre` : undefined}
                    onChange={(event) => {
                      setFallo(null);
                      setNombrando({ ...nombrando, nombre: event.target.value });
                    }}
                  />
                </label>
                <button type="submit">{nombrando.que === "copia" ? t.crear : t.cambiarNombre}</button>
                <button
                  type="button"
                  onClick={() => {
                    setFallo(null);
                    setNombrando(null);
                  }}
                >
                  {t.cancelar}
                </button>
                {fallo?.donde === "nombre" && (
                  <p id={`${id}-nombre`} role="alert" className="motivo">
                    {fallo.texto}
                  </p>
                )}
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
                        disabled={!puedeEditar}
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
                    disabled={!puedeEditar}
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
                    disabled={!puedeEditar}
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
      {fallo?.donde === "pie" && (
        <p role="alert" className="error">
          {fallo.texto}
        </p>
      )}
      <p role="status" className="dicho">
        {aviso}
      </p>
      <div className="botones">
        {ficha && !ficha.factory && (
          <>
            <p role="status" className="estado">
              {!sinGuardar ? "" : vale ? t.sinGuardarTitulo : t.noVale}
            </p>
            <button type="button" className="principal" disabled={!sinGuardar || !vale} onClick={async () => {
                if (await guarda()) setEnfoca(focoTras("guardar"));
              }}
            >
              {t.guardar}
            </button>
          </>
        )}
        <button type="button" ref={cerrar} onClick={() => void cierra()}>
          {t.cerrar}
        </button>
      </div>
    </Dialogo>
  );
}
