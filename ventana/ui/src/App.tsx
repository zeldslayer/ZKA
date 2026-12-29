import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import {
  api,
  type KeyDetail,
  type Level,
  type Options,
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
import { Panel } from "./componentes/Panel.tsx";
import { Teclado, type Colores } from "./componentes/Teclado.tsx";
import { VerTodas } from "./componentes/VerTodas.tsx";
import { borradores as creaBorradores, clave, type Sitio } from "./borradores.ts";
import { flujos, problema, type Boton, type Fila } from "./flujos.ts";
import { png } from "./imagen.ts";
import { useTema } from "./tema.ts";
import { es } from "./textos/es.ts";

const textos = es;

interface Aviso {
  id: number;
  texto: string;
  error: boolean;
  detalles: string[];
}
interface Pregunta {
  titulo: string;
  mensaje: string;
  botones: Boton[];
  filas?: Fila[];
  responde: (id: string | null) => void;
}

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
  const [avisos, setAvisos] = useState<Aviso[]>([]);
  const [pregunta, setPregunta] = useState<Pregunta | null>(null);
  const [todas, setTodas] = useState(false);
  const [menuAbrir, setMenuAbrir] = useState(false);
  const enfocarPanel = useRef(false);
  /** El nivel al que hay que llevar el foco cuando se vea. */
  const enfocarNivel = useRef<Level | null>(null);
  const [pideFoco, setPideFoco] = useState(0);
  const numeroDeAviso = useRef(0);
  const visitado = useRef(0);

  const refresca = () => setVersion((v) => v + 1);

  const avisa = (texto: string, error = false, detalles: string[] = []) => {
    const id = ++numeroDeAviso.current;
    setAvisos((antes) => [...antes.filter((a) => a.texto !== texto), { id, texto, error, detalles }].slice(-4));
    // Lo que solo informa de que ha ido bien se quita solo.
    if (!error && detalles.length === 0 && (texto === textos.avisos.guardado || texto === textos.avisos.exportado)) {
      setTimeout(() => setAvisos((antes) => antes.filter((a) => a.id !== id)), 4000);
    }
  };

  const pregunto = (titulo: string, mensaje: string, botones: Pregunta["botones"], filas?: Pregunta["filas"]) =>
    new Promise<string | null>((listo) =>
      setPregunta({
        titulo,
        mensaje,
        botones,
        ...(filas && { filas }),
        responde: (id) => {
          setPregunta(null);
          listo(id);
        },
      }),
    );

  // Los borradores y los flujos viven fuera de React; se montan una vez.
  const [{ borradores, flujo }] = useState(() => {
    const borradores = creaBorradores({
      envia: api.edit,
      motivo: (error) => problema(error, textos).message,
      falta: () => textos.panel.falta,
    });
    const flujo = flujos({
      api,
      borradores,
      textos,
      pregunta: pregunto,
      avisa,
      refresca,
      reinicia: () => {
        setCapa(null);
        setElegida(null);
        setDetalle(null);
        setPendiente(null);
        setZoom(1);
        setAvisos([]);
      },
      ensena: (rechazado) => {
        const { sitio, error } = rechazado;
        setCapa(sitio.capa);
        setNivel(sitio.nivel);
        setElegida(sitio.tecla);
        enfocarNivel.current = sitio.nivel;
        setPideFoco((n) => n + 1);
        avisa(error!, true);
      },
    });
    return { borradores, flujo };
  });
  useSyncExternalStore(borradores.suscribe, borradores.foto);
  const { hace, continua } = flujo;

  useEffect(() => {
    void api.start().then(async (s) => {
      setInicio(s);
      await flujo.recupera(s.recovery);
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

  // Las secciones solo se calculan mientras «Ver todas» está abierta, se
  // cierre como se cierre.
  useEffect(() => void hace(() => api.showAll(todas)), [todas]);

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

  useEffect(() => {
    const cual = enfocarNivel.current;
    if (!cual || detalle?.id !== elegida) return;
    enfocarNivel.current = null;
    requestAnimationFrame(() => {
      const campo = document.querySelector(`.panel [data-nivel="${cual}"]`);
      (campo?.querySelector<HTMLElement>("input.valor") ?? campo?.querySelector<HTMLElement>("select.valor"))?.focus();
    });
  }, [pideFoco, detalle]);

  const exporta = (que: "kle" | "svg" | "png") =>
    flujo.exporta(async () => {
      if (que === "kle") return api.export({ kle: { layer: capa } });
      if (que === "svg") return api.export({ svg: { layer: capa, fingers: colores === "dedo" } });
      const dibujo = await api.svg(capa, colores === "dedo");
      const bytes = await png(dibujo).catch(() => {
        throw { kind: "refused", message: textos.avisos.sinImagen };
      });
      return api.export({ png: bytes });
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
    void continua(async () => {
      await api.edit({ swap: { one: una, other: otra, layer: capa, only: soloNivel ? nivel : null } });
      setElegida(otra);
    });
  };

  const aplica = (sitio: Sitio) => void borradores.aplica(clave(sitio)).finally(refresca);
  const deshaz = () => void continua(api.undo);
  const rehaz = () => void continua(api.redo);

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
    if (tecla === "o") {
      event.preventDefault();
      void flujo.abre(api.openFile);
    } else if (tecla === "s") {
      event.preventDefault();
      void (event.shiftKey ? flujo.guardaComo() : flujo.guarda());
    } else if (tecla === "z" && !enCampo) {
      event.preventDefault();
      if (event.shiftKey) rehaz();
      else deshaz();
    } else if (tecla === "y" && !enCampo) {
      event.preventDefault();
      rehaz();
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
    setTodas(false);
    void flujo.cierra();
  };
  useEffect(() => {
    const escucha = api.onCloseRequested((id) => {
      // Contestar ya: sin esto, el sistema pregunta por su cuenta.
      void api.closeAck(id);
      cierra.current();
    });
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
        alAbrirPreset={(preset) => void flujo.abre(() => api.openPreset(preset))}
        alAbrirArchivo={() => void flujo.abre(api.openFile)}
        alAbrirUltimo={() => void flujo.abre(api.openRecent)}
        alOlvidar={() => void flujo.olvida()}
        alGuardar={() => void flujo.guarda()}
        alGuardarComo={() => void flujo.guardaComo()}
        alExportar={(que) => void exporta(que)}
        alDeshacer={deshaz}
        alRehacer={rehaz}
        alCapa={(nueva) => void continua(() => setCapa(nueva))}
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
                  onClick={() => void continua(() => {
                    // Cada pulsación lleva al sitio siguiente.
                    const sitio = repetido.places[visitado.current++ % repetido.places.length]!;
                    setCapa(sitio.layer);
                    setNivel(sitio.level);
                    setElegida(sitio.key);
                    enfocaTecla(sitio.key);
                  })}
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
          alElegir={(id) => void continua(() => setElegida(id))}
          alIntercambiar={intercambia}
          alEditar={(id) => {
            if (detalle?.id === id) enfocaValor();
            else {
              void continua(() => {
                enfocarPanel.current = true;
                setElegida(id);
              });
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
          alAplicar={aplica}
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
        archivoDelTeclado={vista.path}
        proyecto={proyecto}
        elegido={elegido}
        opciones={opciones}
        recientes={recientes}
        colores={colores}
        tema={tema}
        textos={textos}
        alAbrirProyecto={() => void abreProyecto(api.openProject)}
        alAbrirUltimoProyecto={() => void abreProyecto(api.openRecentProject)}
        alAbrirUltimoTeclado={() => void flujo.abre(api.openRecent)}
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
        alVerTodas={() => setTodas(true)}
      />
      {todas && (
        <VerTodas
          resultados={resultados}
          textos={textos}
          alCerrar={() => setTodas(false)}
        />
      )}
      <div className="avisos" aria-label={textos.avisos.nombre}>
        {avisos.map((aviso) => (
          <div key={aviso.id} className={aviso.error ? "aviso error" : "aviso"} role={aviso.error ? "alert" : "status"}>
            <div>
              <p>{aviso.texto}</p>
              {aviso.detalles.length > 0 && (
                <ul>
                  {aviso.detalles.map((detalle, i) => (
                    <li key={i}>{detalle}</li>
                  ))}
                </ul>
              )}
            </div>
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
          {pregunta.filas && (
            <ul className="filas">
              {pregunta.filas.map((fila, i) => (
                <li key={i}>
                  <span>{fila.texto}</span>
                  {fila.botones.map((boton) => (
                    <button type="button" key={boton.id} onClick={() => pregunta.responde(boton.id)}>
                      {boton.texto}
                    </button>
                  ))}
                </li>
              ))}
            </ul>
          )}
          <div className="botones">
            {pregunta.botones.map((boton, i) => (
              <button type="button" key={boton.id} className={i === 0 && !pregunta.filas ? "principal" : ""} onClick={() => pregunta.responde(boton.id)}>
                {boton.texto}
              </button>
            ))}
          </div>
        </Dialogo>
      )}
    </div>
  );
}
