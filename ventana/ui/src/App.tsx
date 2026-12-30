import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import {
  api,
  type KeyDetail,
  type Level,
  type LoadScope,
  type Options,
  type Profiles,
  type Project,
  type Recent,
  type Results,
  type Start,
  type Target,
  type View,
} from "./api.ts";
import { Apariencia } from "./componentes/Apariencia.tsx";
import { Barra, Documento } from "./componentes/Barra.tsx";
import { Dialogo } from "./componentes/Dialogo.tsx";
import { claveDe, Estadistica } from "./componentes/Estadistica.tsx";
import { Franja, Importar } from "./componentes/Importar.tsx";
import { Leyenda } from "./componentes/Leyenda.tsx";
import { archivo, Metricas } from "./componentes/Metricas.tsx";
import { NuevoTeclado } from "./componentes/NuevoTeclado.tsx";
import { Opciones } from "./componentes/Opciones.tsx";
import { Panel } from "./componentes/Panel.tsx";
import { Perfil, type OrdenesDePerfil } from "./componentes/Perfil.tsx";
import { Teclado, type Colores } from "./componentes/Teclado.tsx";
import { VerTodas } from "./componentes/VerTodas.tsx";
import type { Elegido } from "./eleccion.ts";
import { borradores as creaBorradores, clave, type Sitio } from "./borradores.ts";
import { focoDePestanas } from "./foco.ts";
import { flujos, problema, type Boton, type Fila } from "./flujos.ts";
import { png } from "./imagen.ts";
import { cambiadas, deFabrica, PERFIL_DE_FABRICA } from "./opciones.ts";
import { importador as creaImportador, type Avance } from "./importacion.ts";
import { cargaLetra, ponLetra, type Letra } from "./letra.ts";
import { useTema } from "./tema.ts";
import { alcancePedido } from "./rotulos.ts";
import { es } from "./textos/es.ts";

const textos = es;
type Pestana = "teclado" | "estadistica";
const PESTANAS: readonly Pestana[] = ["teclado", "estadistica"];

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
  const [letra, setLetra] = useState<Letra>("noto");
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
  const [alcance, setAlcance] = useState<LoadScope>("all");
  const [zoom, setZoom] = useState(1);
  const [pendiente, setPendiente] = useState<string | null>(null);
  const [proyecto, setProyecto] = useState<Project | null>(null);
  const [elegido, setElegido] = useState<Target | null>(null);
  const [opciones, setOpciones] = useState<Options>(() => deFabrica(textos.opciones.categorias));
  const [verOpciones, setVerOpciones] = useState(false);
  const [perfiles, setPerfiles] = useState<Profiles | null>(null);
  const [verPerfiles, setVerPerfiles] = useState(false);
  /** Lo que se dice del perfil dentro de su ventana. */
  const [dichoDePerfil, setDichoDePerfil] = useState("");
  /** Cuántas veces se ha vuelto a la ventana y releído el perfil. */
  const [vueltas, setVueltas] = useState(0);
  const salidaDePerfil = useRef<(() => Promise<boolean>) | null>(null);
  const [avisos, setAvisos] = useState<Aviso[]>([]);
  const [pregunta, setPregunta] = useState<Pregunta | null>(null);
  const [todas, setTodas] = useState(false);
  const [menuAbrir, setMenuAbrir] = useState(false);
  /** El diálogo de elegir teclado, si está abierto. */
  const [nuevo, setNuevo] = useState<null | { cambiar?: { elegido: Elegido | null } }>(null);
  const enfocarPanel = useRef(false);
  /** El nivel al que hay que llevar el foco cuando se vea. */
  const enfocarNivel = useRef<Level | null>(null);
  const [pideFoco, setPideFoco] = useState(0);
  const numeroDeAviso = useRef(0);
  const visitado = useRef(0);
  const [pestana, setPestana] = useState<Pestana>("teclado");
  const [estadisticaVisitada, setEstadisticaVisitada] = useState(false);
  const [foco] = useState(focoDePestanas);
  const tablaDe = () => document.querySelector<HTMLElement>("#panel-estadistica .tabla .cuerpo");
  const cambiaPestana = (nueva: Pestana) => {
    setMenuAbrir(false);
    if (nueva !== pestana) {
      const saliente = document.getElementById(`panel-${pestana}`);
      foco.antes(document.activeElement, saliente, document.getElementById(`pestana-${nueva}`));
    }
    setPestana(nueva);
    if (nueva === "estadistica") setEstadisticaVisitada(true);
  };

  // Ya a la vista: el foco vuelve a la tabla, si era suyo.
  useEffect(() => foco.despues(pestana, tablaDe()), [pestana]);

  const refresca = () => setVersion((v) => v + 1);

  const avisa = (texto: string, error = false, detalles: string[] = [], pasajero = false) => {
    const id = ++numeroDeAviso.current;
    setAvisos((antes) => [...antes.filter((a) => a.texto !== texto), { id, texto, error, detalles }].slice(-4));
    // Lo que solo informa de que ha ido bien se quita solo.
    if (!error && detalles.length === 0 && (pasajero || texto === textos.avisos.guardado || texto === textos.avisos.exportado)) {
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
  const [{ borradores, flujo, importador }] = useState(() => {
    const importador = creaImportador({
      empieza: api.importStart,
      convertir: async (mensaje) =>
        (await pregunto(textos.importar.convertirTitulo, mensaje, [
          { id: "si", texto: textos.importar.convertir },
          { id: "no", texto: textos.dialogo.cancelar, foco: true },
        ])) === "si",
      recuperar: async (mensaje) => {
        if (!(await flujo.preguntaRecuperar(mensaje))) return false;
        await api.recoverProject(false);
        return true;
      },
      motivo: (error) => problema(error, textos),
    });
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
      importando: importador.enMarcha,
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
        setPestana("teclado");
        setCapa(sitio.capa);
        setNivel(sitio.nivel);
        setElegida(sitio.tecla);
        enfocarNivel.current = sitio.nivel;
        setPideFoco((n) => n + 1);
        avisa(error!, true);
      },
    });
    return { borradores, flujo, importador };
  });
  useSyncExternalStore(borradores.suscribe, borradores.foto);
  const importacion = useSyncExternalStore(importador.suscribe, importador.estado);
  const { hace, continua } = flujo;

  useEffect(() => {
    void api.start().then(async (s) => {
      // Antes del primer dibujo.
      ponLetra(s.font);
      setLetra(s.font);
      await cargaLetra();
      setInicio(s);
      await flujo.recupera(s.recovery);
    });
    const escucha = api.onChanged(refresca);
    // Lo que se calculase antes de estar escuchando.
    void escucha.then(refresca);
    return () => void escucha.then((quita) => quita());
  }, []);

  const pedido = alcancePedido(colores, alcance);
  useEffect(() => {
    let vigente = true;
    void Promise.all([
      api.view(capa, nivel, pedido),
      api.results(),
      elegida ? api.key(elegida, capa).catch(() => null) : null,
      api.recent(),
      api.profiles(),
    ]).then(([v, r, k, usados, hay]) => {
      if (!vigente) return;
      // La capa a la vista puede haber desaparecido al deshacer.
      if (capa && !v.layers.includes(capa)) return setCapa(null);
      setVista(v);
      setResultados(r);
      setDetalle(k);
      setRecientes(usados);
      setPerfiles(hay);
    });
    return () => {
      vigente = false;
    };
    // Al abrir «Opciones» se vuelve a mirar la carpeta de perfiles.
  }, [version, capa, nivel, pedido, elegida, verOpciones, verPerfiles]);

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

  const proyectoActual = useRef<Project | null>(null);
  proyectoActual.current = proyecto;
  const abreImportar = () => importador.abre(proyectoActual.current?.path ?? null);
  const corrigeImportar = () => importador.corrige(proyectoActual.current?.path ?? null);

  const llega = (avance: Avance) => {
    const que = importador.llega(avance);
    if (que === "hecho") {
      // La sesión ya ha pasado al proyecto y elegido el texto nuevo.
      if (avance.project) {
        setProyecto({ path: avance.project.path, targets: avance.project.targets });
        setElegido(avance.project.chosen);
      }
      avisa(avance.summary ?? "", false, avance.warnings);
      refresca();
    }
    // Se vuelve al diálogo, salvo que haya otro a la vista.
    if (que === "fallo" && !document.querySelector("dialog[open]")) corrigeImportar();
  };
  const enMarcha = importador.enMarcha();
  useEffect(() => {
    if (!enMarcha) return;
    let espera = 0;
    let sigue = true;
    const pregunta = async () => {
      await api.importProgress().then(llega, (error) => avisa(problema(error, textos).message, true));
      if (sigue) espera = window.setTimeout(() => void pregunta(), 200);
    };
    void pregunta();
    return () => {
      sigue = false;
      window.clearTimeout(espera);
    };
  }, [enMarcha]);

  const eligeArchivos = (carpeta: boolean) =>
    void hace(async () => {
      const fuentes = await (carpeta ? api.pickImportFolder() : api.pickImportFiles());
      if (fuentes) importador.pon({ fuentes });
    });
  const eligeProyecto = (existente: boolean) =>
    void hace(async () => {
      const elegido = await api.pickImportProject(existente);
      if (!elegido) return;
      if (!existente) return importador.pon({ archivoNuevo: elegido });
      await importador.eligeExistente(elegido, () => flujo.mirando(() => api.importCorpora(elegido.id)));
    });
  const cancelaImportacion = () =>
    void hace(async () => {
      if (!(await api.cancelImport())) avisa(textos.importar.yaGuardando);
    });
  const cierraProyecto = () => {
    setProyecto(null);
    setElegido(null);
    void hace(() => api.choose(null).then(() => api.closeProject()));
  };
  const eligeTexto = (target: Target | null) => {
    setElegido(target);
    void hace(() => api.choose(target));
  };

  const exporta = (que: "kle" | "svg" | "png") =>
    flujo.exporta(async () => {
      if (que === "kle") return api.export({ kle: { layer: capa } });
      // Con la vista por carga, la imagen lleva la carga y su escala.
      const porCarga = colores === "carga";
      // Lo mismo que se ve: todo o solo el nivel a la vista.
      const solo = alcance === "visible" ? nivel : null;
      if (colores === "esfuerzo" && que === "svg") return api.export({ effort_svg: { layer: capa } });
      if (que === "svg") {
        return api.export(porCarga ? { load_svg: { layer: capa, level: solo } } : { svg: { layer: capa, fingers: true } });
      }
      const dibujo = await (colores === "esfuerzo" ? api.svgEffort(capa) : porCarga ? api.svgLoad(capa, solo) : api.svg(capa, true));
      const bytes = await png(dibujo).catch(() => {
        throw { kind: "refused", message: textos.avisos.sinImagen };
      });
      return api.export({ png: bytes });
    });

  const abreProyecto = (abrir: () => Promise<Project | null>) =>
    hace(async () => {
      const nuevo = await flujo.abreProyecto(abrir);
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
    if (control && !event.altKey && (tecla === "1" || tecla === "2")) {
      event.preventDefault();
      cambiaPestana(PESTANAS[Number(tecla) - 1]!);
      return;
    }
    if (tecla === "escape" && pendiente) setPendiente(null);
    if (!control || event.altKey) return;
    const enCampo = event.target instanceof HTMLInputElement && (event.target.type === "text" || event.target.type === "search");
    // Lo que cambia el teclado, solo viéndolo.
    if ("zy".includes(tecla) && pestana !== "teclado") return;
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
  cierra.current = async () => {
    // Antes, lo que quede sin guardar en un perfil.
    if (salidaDePerfil.current && !(await salidaDePerfil.current())) return;
    setVerPerfiles(false);
    setTodas(false);
    setVerOpciones(false);
    setNuevo(null);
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

  /** El perfil en uso puede haber cambiado o desaparecido por fuera. */
  const relee = () =>
    hace(async () => {
      const dicho = await api.rereadProfile();
      dicho.forEach((texto) => avisa(texto));
      if (dicho.length) setDichoDePerfil(dicho.join(" "));
      setPerfiles(await api.profiles());
    });
  const releeAhora = useRef(relee);
  releeAhora.current = relee;
  useEffect(() => {
    const vuelve = () => void releeAhora.current().then(() => setVueltas((n) => n + 1));
    window.addEventListener("focus", vuelve);
    return () => window.removeEventListener("focus", vuelve);
  }, []);

  // Lo que se rechace lo dice la ventana de perfiles, dentro de ella.
  const dentro = <T,>(orden: () => Promise<T>) => orden().finally(refresca);
  const ordenesDePerfil: OrdenesDePerfil = {
    ficha: (id) => api.profileSheet(id),
    // Mirar no cambia nada: no se vuelve a pedir todo.
    mira: (id, draft) => api.checkProfile(id, draft).catch(() => false as const),
    guarda: (id, draft, visto) => dentro(() => api.saveProfile(id, draft, visto)),
    usa: (id) => dentro(() => api.useProfile(id)),
    copia: (id, nombre) => dentro(() => api.copyProfile(id, nombre)),
    renombra: (id, nombre) => dentro(() => api.renameProfile(id, nombre)),
    restaura: (id) => dentro(() => api.resetProfile(id)),
    borra: (id) =>
      dentro(() => api.deleteProfile(id)).then((dicho) => {
        dicho.forEach((texto) => avisa(texto));
        return dicho.join(" ");
      }),
  };

  if (!vista || !inicio) return null;

  const nuevos = vista.repeated.filter((r) => r.new);

  return (
    <div className="ventana">
      <header className="comun">
        <div
          role="tablist"
          aria-label={textos.pestanas.nombre}
          className="pestanas"
          onKeyDown={(event) => {
            if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
            event.preventDefault();
            const otra = pestana === "teclado" ? "estadistica" : "teclado";
            cambiaPestana(otra);
            document.getElementById(`pestana-${otra}`)?.focus();
          }}
        >
          {PESTANAS.map((p, i) => (
            <button
              type="button"
              role="tab"
              key={p}
              id={`pestana-${p}`}
              aria-controls={`panel-${p}`}
              aria-selected={pestana === p}
              tabIndex={pestana === p ? 0 : -1}
              title={`Ctrl+${i + 1}`}
              onClick={() => cambiaPestana(p)}
            >
              {textos.pestanas[p]}
            </button>
          ))}
        </div>
        <button type="button" onClick={() => void abreProyecto(api.openProject)}>
          {textos.texto.abrirProyecto}
        </button>
        {proyecto && (
          <>
            <span className="ruta" title={proyecto.path}>
              {archivo(proyecto.path)}
            </span>
            {proyecto.targets.length ? (
              <select
                className="texto-elegido"
                aria-label={textos.texto.elegir}
                value={elegido ? claveDe(elegido) : ""}
                onChange={(event) => eligeTexto(proyecto.targets.find((x) => claveDe(x) === event.target.value) ?? null)}
              >
                <option value="" disabled>
                  {textos.texto.elegir}
                </option>
                {proyecto.targets.map((target) => (
                  <option key={claveDe(target)} value={claveDe(target)}>
                    {target.label}
                  </option>
                ))}
              </select>
            ) : (
              <span>{textos.texto.sinTextos}</span>
            )}
            <button type="button" className="discreto" onClick={cierraProyecto}>
              {textos.texto.cerrar}
            </button>
          </>
        )}
        <button type="button" className="importar-textos" onClick={abreImportar}>
          {textos.importar.abrir}
        </button>
        <Apariencia
          letra={letra}
          textos={textos.apariencia}
          alElegir={(nueva) => {
            setLetra(nueva);
            ponLetra(nueva);
            void hace(() => api.setFont(nueva));
          }}
        />
      </header>
      <Franja importador={importador} textos={textos} alCancelar={cancelaImportacion} alCorregir={corrigeImportar} />
      <div className="paneles">
        <div role="tabpanel" id="panel-teclado" aria-labelledby="pestana-teclado" className={pestana === "teclado" ? "panel-teclado" : "panel-teclado oculto"}>
      <Barra
        vista={vista}
        recientes={recientes}
        capa={capa}
        nivel={nivel}
        soloNivel={soloNivel}
        colores={colores}
        textos={textos}
        menuAbrir={menuAbrir}
        alMenuAbrir={setMenuAbrir}
        alNuevo={() => setNuevo({})}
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
      />
      <main>
        <Documento
          vista={vista}
          colores={colores}
          alcance={alcance}
          zoom={zoom}
          textos={textos.barra}
          alAlcance={setAlcance}
          alZoom={setZoom}
          // Lo escrito a medias se aplica antes de mirar qué hay abierto.
          alCambiar={() => void continua(async () => setNuevo({ cambiar: { elegido: await api.currentChoice() } }))}
        />
        {vista.warning && (
          <p className="franja" role="alert">
            {vista.warning}
          </p>
        )}
        {resultados?.warning && (
          <p className="franja" role="alert">
            {resultados.warning}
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
        <Leyenda vista={vista} colores={colores} tema={tema} todos={textos} hayProyecto={proyecto !== null} hayTexto={elegido !== null} />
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
        cambiadas={
          cambiadas(opciones, textos.opciones.categorias, vista.has_numpad).length +
          (perfiles && perfiles.chosen !== PERFIL_DE_FABRICA ? 1 : 0)
        }
        recientes={recientes}
        colores={colores}
        tema={tema}
        textos={textos}
        alAbrirProyecto={() => void abreProyecto(api.openProject)}
        alAbrirUltimoProyecto={() => void abreProyecto(api.openRecentProject)}
        alAbrirUltimoTeclado={() => void flujo.abre(api.openRecent)}
        alImportar={abreImportar}
        alVerOpciones={() => {
          setDichoDePerfil("");
          void relee().then(() => setVerOpciones(true));
        }}
        alVerTodas={() => setTodas(true)}
      />
        </div>
        <div role="tabpanel" id="panel-estadistica" aria-labelledby="pestana-estadistica" onFocus={(e) => foco.entra(e.target, tablaDe())} className={pestana === "estadistica" ? "panel-estadistica" : "panel-estadistica oculto"}>
          <Estadistica
            visitada={estadisticaVisitada}
            version={version}
            proyecto={proyecto}
            elegido={elegido}
            textos={textos}
            hace={hace}
            avisa={avisa}
            alAbrirProyecto={() => void abreProyecto(api.openProject)}
            alImportar={abreImportar}
          />
        </div>
      </div>
      {importacion.abierto && (
        <Importar
          importador={importador}
          abierto={proyecto ? archivo(proyecto.path) : null}
          corpus={proyecto?.targets.filter((x) => x.kind === "corpus") ?? []}
          textos={textos}
          alElegirArchivos={eligeArchivos}
          alElegirProyecto={eligeProyecto}
        />
      )}
      {nuevo && (
        <NuevoTeclado
          {...nuevo}
          tema={tema}
          textos={textos}
          avisa={(error) => avisa(problema(error, textos).message, true)}
          alCerrar={() => setNuevo(null)}
          alCrear={(elegido) => {
            setNuevo(null);
            setPestana("teclado");
            void flujo.abre(() => api.newKeyboard(elegido));
          }}
        />
      )}
      {verOpciones && (
        <Opciones
          opciones={opciones}
          hayNumerico={vista.has_numpad}
          textos={textos}
          perfiles={perfiles}
          alCambiar={(nuevas) => {
            setOpciones(nuevas);
            void hace(() => api.setOptions(nuevas));
          }}
          alPerfil={(id) => void hace(() => api.useProfile(id))}
          alVerPerfiles={() => void relee().then(() => setVerPerfiles(true))}
          dicho={dichoDePerfil}
          alCerrar={() => setVerOpciones(false)}
        />
      )}
      {verPerfiles && perfiles && (
        <Perfil
          perfiles={perfiles}
          textos={textos.perfil}
          grupos={textos.opciones.esfuerzo}
          ordenes={ordenesDePerfil}
          pregunta={pregunto}
          salida={salidaDePerfil}
          dicho={dichoDePerfil}
          vueltas={vueltas}
          motivo={(error) => problema(error, textos).message}
          alCerrar={() => {
            setDichoDePerfil("");
            setVerPerfiles(false);
          }}
        />
      )}
      {todas && (
        <VerTodas
          resultados={resultados}
          textos={textos}
          alCerrar={() => setTodas(false)}
        />
      )}
      <div className={pestana === "estadistica" ? "avisos aparte" : "avisos"} aria-label={textos.avisos.nombre}>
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
              <button
                type="button"
                key={boton.id}
                data-foco={boton.foco || undefined}
                className={i === 0 && !pregunta.filas ? "principal" : ""}
                onClick={() => pregunta.responde(boton.id)}>
                {boton.texto}
              </button>
            ))}
          </div>
        </Dialogo>
      )}
    </div>
  );
}
