import { useEffect, useRef, useState } from "react";
import {
  api,
  type Edit,
  type KeyDetail,
  type Level,
  type Options,
  type Problem,
  type Project,
  type Recent,
  type Results,
  type Start,
  type Target,
  type View,
} from "./api.ts";
import { Barra, Documento } from "./componentes/Barra.tsx";
import { Dialogo } from "./componentes/Dialogo.tsx";
import { Leyenda } from "./componentes/Leyenda.tsx";
import { Metricas } from "./componentes/Metricas.tsx";
import { Panel, type Borrador } from "./componentes/Panel.tsx";
import { Teclado, type Colores } from "./componentes/Teclado.tsx";
import { VerTodas } from "./componentes/VerTodas.tsx";
import { png } from "./imagen.ts";
import { useTema } from "./tema.ts";
import { es } from "./textos/es.ts";

const textos = es;

interface Aviso {
  id: number;
  texto: string;
  error: boolean;
}
interface Pregunta {
  titulo: string;
  mensaje: string;
  botones: { id: string; texto: string }[];
  responde: (id: string | null) => void;
}

const problema = (error: unknown): Problem =>
  typeof error === "object" && error !== null && "kind" in error
    ? (error as Problem)
    : { kind: "refused", message: textos.avisos.fallo(String(error)) };

export function App() {
  const tema = useTema();
  const [inicio, setInicio] = useState<Start | null>(null);
  const [vista, setVista] = useState<View | null>(null);
  const [resultados, setResultados] = useState<Results | null>(null);
  const [detalle, setDetalle] = useState<KeyDetail | null>(null);
  const [recientes, setRecientes] = useState<Recent>({ keyboard: null, project: null });
  /** Sube cuando hay que volver a pedirlo todo. */
  const [version, setVersion] = useState(0);
  const [elegida, setElegida] = useState<string | null>(null);
  const [capa, setCapa] = useState<string | null>(null);
  const [nivel, setNivel] = useState<Level>("plain");
  const [soloNivel, setSoloNivel] = useState(false);
  const [colores, setColores] = useState<Colores>("dedo");
  const [zoom, setZoom] = useState(1);
  const [pendiente, setPendiente] = useState<string | null>(null);
  const [proyecto, setProyecto] = useState<Project | null>(null);
  const [elegido, setElegido] = useState<Target | null>(null);
  const [opciones, setOpciones] = useState<Options>({ scope: "text", thumbs: "include", shift: "opposite", caps_lock: false });
  const [borradores, setBorradores] = useState<Record<string, Borrador>>({});
  const [avisos, setAvisos] = useState<Aviso[]>([]);
  const [pregunta, setPregunta] = useState<Pregunta | null>(null);
  const [todas, setTodas] = useState(false);
  const [menuAbrir, setMenuAbrir] = useState(false);
  const enfocarPanel = useRef(false);
  const numeroDeAviso = useRef(0);
  const visitado = useRef(0);

  const refresca = () => setVersion((v) => v + 1);

  const avisa = (texto: string, error = false) => {
    const id = ++numeroDeAviso.current;
    setAvisos((antes) => [...antes.filter((a) => a.texto !== texto), { id, texto, error }].slice(-4));
    // Lo que solo informa de que ha ido bien se quita solo.
    if (!error && (texto === textos.avisos.guardado || texto === textos.avisos.exportado)) {
      setTimeout(() => setAvisos((antes) => antes.filter((a) => a.id !== id)), 4000);
    }
  };

  /** Hace algo; lo que se rechaza se dice, y después se vuelve a pedir todo. */
  const hace = async (accion: () => Promise<unknown>) => {
    try {
      await accion();
    } catch (error) {
      avisa(problema(error).message, true);
    } finally {
      refresca();
    }
  };

  const pregunto = (titulo: string, mensaje: string, botones: Pregunta["botones"]) =>
    new Promise<string | null>((listo) =>
      setPregunta({
        titulo,
        mensaje,
        botones,
        responde: (id) => {
          setPregunta(null);
          listo(id);
        },
      }),
    );

  useEffect(() => {
    void api.start().then(async (s) => {
      setInicio(s);
      if (!s.recovery) return;
      const d = textos.dialogo;
      const respuesta = await pregunto(d.recuperarTitulo, d.recuperar(s.recovery.name, s.recovery.path), [
        { id: "si", texto: d.recuperarSi },
        { id: "no", texto: d.recuperarNo },
        { id: "luego", texto: d.despues },
      ]);
      if (respuesta === "si") await hace(api.recover);
      if (respuesta === "no") await hace(api.discardRecovery);
    });
    const escucha = api.onChanged(refresca);
    // Lo que se calculase antes de estar escuchando.
    void escucha.then(refresca);
    return () => void escucha.then((quita) => quita());
  }, []);

  useEffect(() => {
    let vigente = true;
    void Promise.all([
      api.view(capa, nivel),
      api.results(),
      elegida ? api.key(elegida, capa).catch(() => null) : null,
      api.recent(),
    ]).then(([v, r, k, usados]) => {
      if (!vigente) return;
      // La capa a la vista puede haber desaparecido al deshacer.
      if (capa && !v.layers.includes(capa)) return setCapa(null);
      setVista(v);
      setResultados(r);
      setDetalle(k);
      setRecientes(usados);
    });
    return () => {
      vigente = false;
    };
  }, [version, capa, nivel, elegida]);

  // La primera vez que se ve el teclado.
  const hayVista = vista !== null && inicio !== null;
  useEffect(() => {
    if (hayVista) requestAnimationFrame(() => requestAnimationFrame(() => void api.ready()));
  }, [hayVista]);

  const enfocaTecla = (id: string | null) =>
    id && document.querySelector<SVGGElement>(`[data-tecla="${CSS.escape(id)}"]`)?.focus();
  // El valor del nivel a la vista; si está vacío, su clase.
  const enfocaValor = () => {
    const nivel = document.querySelector(".panel .a-la-vista");
    (nivel?.querySelector<HTMLElement>("input.valor") ?? nivel?.querySelector("select"))?.focus();
  };

  useEffect(() => {
    if (enfocarPanel.current && detalle && detalle.id === elegida) {
      enfocarPanel.current = false;
      enfocaValor();
    }
  }, [detalle]);

  const reinicia = () => {
    setCapa(null);
    setElegida(null);
    setDetalle(null);
    setPendiente(null);
    setBorradores({});
    setZoom(1);
    setAvisos([]);
  };

  /** Falso si al final no se ha guardado. */
  const guardaComo = async () => {
    const hecho = await api.saveAs();
    if (hecho) avisa(textos.avisos.guardado);
    return hecho;
  };
  const guarda = async (): Promise<boolean> => {
    try {
      try {
        await api.save(false);
      } catch (error) {
        const { kind, message } = problema(error);
        if (kind === "needs_path") return await guardaComo();
        if (kind !== "changed") throw error;
        const d = textos.dialogo;
        const respuesta = await pregunto(d.pisarTitulo, message, [
          { id: "pisar", texto: d.pisar },
          { id: "como", texto: textos.barra.guardarComo },
          { id: "no", texto: d.cancelar },
        ]);
        if (respuesta === "como") return await guardaComo();
        if (respuesta !== "pisar") return false;
        await api.save(true);
      }
      avisa(textos.avisos.guardado);
      return true;
    } catch (error) {
      avisa(problema(error).message, true);
      return false;
    } finally {
      refresca();
    }
  };

  /** Antes de perder cambios sin guardar, se pregunta. */
  const protege = async (accion: (descartar: boolean) => Promise<unknown>) => {
    const ahora = await api.view(null, "plain");
    if (ahora.dirty) {
      const d = textos.dialogo;
      const respuesta = await pregunto(d.cambiosTitulo, d.cambios(ahora.name), [
        { id: "guardar", texto: d.guardar },
        { id: "descartar", texto: d.descartar },
        { id: "cancelar", texto: d.cancelar },
      ]);
      if (respuesta === "guardar") {
        if (!(await guarda())) return;
      } else if (respuesta !== "descartar") return;
      await accion(respuesta === "descartar");
    } else await accion(false);
  };

  const abre = (abrir: () => Promise<string[] | null>) =>
    protege(() =>
      hace(async () => {
        const notas = await abrir();
        if (!notas) return;
        reinicia();
        notas.forEach((nota) => avisa(nota));
      }),
    );

  const exporta = (que: "kle" | "svg" | "png") =>
    hace(async () => {
      let notas: string[] | null;
      if (que === "kle") notas = await api.export({ kle: { layer: capa } });
      else if (que === "svg") notas = await api.export({ svg: { layer: capa, fingers: colores === "dedo" } });
      else {
        const dibujo = await api.svg(capa, colores === "dedo");
        const bytes = await png(dibujo).catch(() => {
          throw { kind: "refused", message: textos.avisos.sinImagen };
        });
        notas = await api.export({ png: bytes });
      }
      if (!notas) return;
      avisa(textos.avisos.exportado);
      notas.forEach((nota) => avisa(nota));
    });

  const abreProyecto = (abrir: () => Promise<Project | null>) =>
    hace(async () => {
      const nuevo = await abrir();
      if (!nuevo) return;
      setProyecto(nuevo);
      // Con un solo texto no hay nada que elegir.
      const unico = nuevo.targets.length === 1 ? nuevo.targets[0]! : null;
      setElegido(unico);
      if (unico) await api.choose(unico);
    });

  const intercambia = (una: string, otra: string) => {
    setPendiente(null);
    void hace(async () => {
      await api.edit({ swap: { one: una, other: otra, layer: capa, only: soloNivel ? nivel : null } });
      setElegida(otra);
    });
  };

  const borrador = (clave: string, nuevo: Borrador | null) =>
    setBorradores((antes) => {
      const despues = { ...antes };
      if (nuevo) despues[clave] = nuevo;
      else delete despues[clave];
      return despues;
    });

  const aplica = async (edit: Edit, clave: string, escrito: Borrador) => {
    try {
      await api.edit(edit);
      borrador(clave, null);
    } catch (error) {
      borrador(clave, { ...escrito, error: problema(error).message });
    } finally {
      refresca();
    }
  };

  const atajos = useRef<(event: KeyboardEvent) => void>(() => {});
  atajos.current = (event) => {
    const tecla = event.key.toLowerCase();
    const control = event.ctrlKey || event.metaKey;
    // Lo que el motor haría por su cuenta: recargar, imprimir, buscar.
    if (tecla === "f5" || tecla === "f3" || (control && "rpfgju".includes(tecla) && tecla.length === 1)) {
      event.preventDefault();
    }
    if (document.querySelector("dialog[open]")) return;
    if (tecla === "escape" && pendiente) setPendiente(null);
    if (!control || event.altKey) return;
    const enCampo = event.target instanceof HTMLInputElement && event.target.type === "text";
    const salir = () => (document.activeElement as HTMLElement | null)?.blur?.();
    if (tecla === "o") {
      event.preventDefault();
      void abre(api.openFile);
    } else if (tecla === "s") {
      event.preventDefault();
      salir();
      void (event.shiftKey ? hace(guardaComo) : guarda());
    } else if (tecla === "z" && !enCampo) {
      event.preventDefault();
      void hace(event.shiftKey ? api.redo : api.undo);
    } else if (tecla === "y" && !enCampo) {
      event.preventDefault();
      void hace(api.redo);
    }
  };
  useEffect(() => {
    const teclea = (event: KeyboardEvent) => atajos.current(event);
    const menu = (event: Event) => {
      if (!(event.target instanceof HTMLInputElement)) event.preventDefault();
    };
    window.addEventListener("keydown", teclea);
    window.addEventListener("contextmenu", menu);
    return () => {
      window.removeEventListener("keydown", teclea);
      window.removeEventListener("contextmenu", menu);
    };
  }, []);

  const cierra = useRef<() => void>(() => {});
  cierra.current = () => {
    if (pregunta) return;
    setTodas(false);
    void protege((descartar) => hace(() => api.quit(descartar)));
  };
  useEffect(() => {
    const escucha = api.onCloseRequested(() => cierra.current());
    return () => void escucha.then((quita) => quita());
  }, []);

  if (!vista || !inicio) return null;

  const nuevos = vista.repeated.filter((r) => r.new);

  return (
    <div className="ventana">
      <Barra
        vista={vista}
        presets={inicio.presets}
        recientes={recientes}
        capa={capa}
        nivel={nivel}
        soloNivel={soloNivel}
        colores={colores}
        zoom={zoom}
        textos={textos}
        menuAbrir={menuAbrir}
        alMenuAbrir={setMenuAbrir}
        alAbrirPreset={(preset) => void abre(() => api.openPreset(preset))}
        alAbrirArchivo={() => void abre(api.openFile)}
        alAbrirUltimo={() => void abre(api.openRecent)}
        alOlvidar={() => void hace(api.forgetRecent)}
        alGuardar={() => void guarda()}
        alGuardarComo={() => void hace(guardaComo)}
        alExportar={(que) => void exporta(que)}
        alDeshacer={() => void hace(api.undo)}
        alRehacer={() => void hace(api.redo)}
        alCapa={setCapa}
        alNivel={setNivel}
        alSoloNivel={setSoloNivel}
        alColores={setColores}
        alZoom={setZoom}
      />
      <main>
        <Documento vista={vista} textos={textos.barra} />
        {vista.warning && (
          <p className="franja" role="alert">
            {vista.warning}
          </p>
        )}
        {nuevos.length > 0 && (
          <ul className="franja repetidos-nuevos" aria-live="polite">
            {nuevos.map((repetido) => (
              <li key={repetido.grapheme}>
                <button
                  type="button"
                  title={textos.teclado.ir}
                  onClick={() => {
                    // Cada pulsación lleva al sitio siguiente.
                    const sitio = repetido.places[visitado.current++ % repetido.places.length]!;
                    setCapa(sitio.layer);
                    setNivel(sitio.level);
                    setElegida(sitio.key);
                    enfocaTecla(sitio.key);
                  }}
                >
                  <svg viewBox="0 0 20 20" aria-hidden="true">
                    <path d="M10 1 19 18H1Z" />
                    <rect x="9" y="7" width="2" height="6" />
                    <rect x="9" y="14.5" width="2" height="2" />
                  </svg>
                  {repetido.sentence}
                </button>
              </li>
            ))}
          </ul>
        )}
        {pendiente && (
          <p className="indicacion" role="status">
            {textos.teclado.elegirDestino(pendiente)}
          </p>
        )}
        <Teclado
          vista={vista}
          colores={colores}
          tema={tema}
          textos={textos.teclado}
          elegida={elegida}
          pendiente={pendiente}
          zoom={zoom}
          alCambiarZoom={setZoom}
          alElegir={setElegida}
          alIntercambiar={intercambia}
          alEditar={(id) => {
            if (detalle?.id === id) enfocaValor();
            else {
              enfocarPanel.current = true;
              setElegida(id);
            }
          }}
          alDejar={() => setPendiente(null)}
        />
        <Leyenda vista={vista} colores={colores} tema={tema} textos={textos.leyenda} />
        <Panel
          detalle={detalle}
          dedos={inicio.fingers}
          nivel={nivel}
          capa={capa}
          borradores={borradores}
          esperando={pendiente !== null}
          textos={textos}
          alBorrador={borrador}
          alAplicar={(edit, clave, escrito) => void aplica(edit, clave, escrito)}
          alDedo={(edit) => void hace(() => api.edit(edit))}
          alIntercambiarCon={() => {
            setPendiente(pendiente ? null : detalle!.id);
            enfocaTecla(detalle!.id);
          }}
          alSalir={() => enfocaTecla(elegida)}
        />
      </main>
      <Metricas
        resultados={resultados}
        proyecto={proyecto}
        elegido={elegido}
        opciones={opciones}
        recientes={recientes}
        colores={colores}
        tema={tema}
        textos={textos}
        alAbrirProyecto={() => void abreProyecto(api.openProject)}
        alAbrirUltimoProyecto={() => void abreProyecto(api.openRecentProject)}
        alAbrirUltimoTeclado={() => void abre(api.openRecent)}
        alCerrarProyecto={() => {
          setProyecto(null);
          setElegido(null);
          void hace(() => api.choose(null).then(() => api.closeProject()));
        }}
        alElegir={(target) => {
          setElegido(target);
          void hace(() => api.choose(target));
        }}
        alCambiarOpciones={(nuevas) => {
          setOpciones(nuevas);
          void hace(() => api.setOptions(nuevas));
        }}
        alVerTodas={() => {
          setTodas(true);
          void hace(() => api.showAll(true));
        }}
      />
      {todas && (
        <VerTodas
          resultados={resultados}
          textos={textos}
          alCerrar={() => {
            setTodas(false);
            void hace(() => api.showAll(false));
          }}
        />
      )}
      <div className="avisos" aria-label={textos.avisos.nombre}>
        {avisos.map((aviso) => (
          <div key={aviso.id} className={aviso.error ? "aviso error" : "aviso"} role={aviso.error ? "alert" : "status"}>
            <p>{aviso.texto}</p>
            <button
              type="button"
              className="icono"
              aria-label={textos.avisos.cerrar}
              onClick={() => setAvisos((antes) => antes.filter((a) => a.id !== aviso.id))}
            >
              ×
            </button>
          </div>
        ))}
      </div>
      {pregunta && (
        <Dialogo titulo={pregunta.titulo} alCancelar={() => pregunta.responde(null)}>
          <p>{pregunta.mensaje}</p>
          <div className="botones">
            {pregunta.botones.map((boton, i) => (
              <button type="button" key={boton.id} className={i === 0 ? "principal" : ""} onClick={() => pregunta.responde(boton.id)}>
                {boton.texto}
              </button>
            ))}
          </div>
        </Dialogo>
      )}
    </div>
  );
}
