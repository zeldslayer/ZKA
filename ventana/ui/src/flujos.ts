/** Lo que la ventana hace en varios pasos. */
import type { Api, Offer, Problem, Project } from "./api.ts";
import type { Borrador, Borradores } from "./borradores.ts";
import type { Textos } from "./textos/es.ts";

export interface Boton {
  id: string;
  texto: string;
  /** El foco empieza aquí, y no en el primero. */
  foco?: boolean;
}
/** Una línea de una pregunta con sus propios botones. */
export interface Fila {
  texto: string;
  botones: Boton[];
}

export interface Ventana {
  api: Api;
  borradores: Borradores;
  textos: Textos;
  pregunta: (titulo: string, mensaje: string, botones: Boton[], filas?: Fila[]) => Promise<string | null>;
  /** Un aviso; con `detalles`, van todos dentro de él. */
  avisa: (texto: string, error?: boolean, detalles?: string[]) => void;
  /** Lleva el foco al campo rechazado y dice por qué. */
  ensena: (rechazado: Borrador) => void;
  /** Hay una importación sin acabar. */
  importando: () => boolean;
  /** Se ha abierto otro teclado. */
  reinicia: () => void;
  refresca: () => void;
}

export function flujos(ventana: Ventana) {
  // Mientras hay una pregunta a la vista no se hace otra.
  let preguntando = false;
  const v: Ventana = {
    ...ventana,
    async pregunta(...con) {
      preguntando = true;
      try {
        return await ventana.pregunta(...con);
      } finally {
        preguntando = false;
      }
    },
  };
  /** Antes de seguir, lo escrito se aplica; si se rechaza, no se sigue. */
  async function resuelto(): Promise<boolean> {
    if (!v.borradores.hay()) return true;
    const rechazado = await v.borradores.resuelve();
    // Lo aplicado se ve ya, también detrás de una pregunta.
    v.refresca();
    if (rechazado) v.ensena(rechazado);
    return !rechazado;
  }

  /** Hace algo; lo que se rechaza se dice, y después se vuelve a pedir todo. */
  async function hace<T>(accion: () => Promise<T>): Promise<T | false> {
    try {
      return await accion();
    } catch (error) {
      v.avisa(problema(error, v.textos).message, true);
      return false;
    } finally {
      v.refresca();
    }
  }

  const dice = (texto: string) => {
    // Algo escrito mientras tanto: aún no está guardado.
    if (!v.borradores.hay()) v.avisa(texto);
  };

  /** Falso si al final no se ha guardado. */
  async function preguntaRuta(): Promise<boolean> {
    const hecho = await v.api.saveAs();
    if (hecho) dice(v.textos.avisos.guardado);
    return hecho;
  }

  async function escribeArchivo(): Promise<boolean> {
    try {
      await v.api.save(false);
    } catch (error) {
      const { kind, message } = problema(error, v.textos);
      if (kind === "needs_path") return preguntaRuta();
      if (kind !== "changed" && kind !== "missing") throw error;
      const d = v.textos.dialogo;
      const falta = kind === "missing";
      const respuesta = await v.pregunta(falta ? d.faltaTitulo : d.pisarTitulo, message, [
        { id: "pisar", texto: falta ? d.escribir : d.pisar },
        { id: "como", texto: v.textos.barra.guardarComo },
        { id: "no", texto: d.cancelar },
      ]);
      if (respuesta === "como") return preguntaRuta();
      if (respuesta !== "pisar") return false;
      await v.api.save(true);
    }
    dice(v.textos.avisos.guardado);
    return true;
  }

  /** Lo escrito se aplica y, si hay cambios sin guardar, se pregunta. */
  async function protege(accion: (descartar: boolean) => Promise<unknown>): Promise<void> {
    if (!(await resuelto())) return;
    const ahora = await v.api.view(null, "plain");
    if (!ahora.dirty) return void (await accion(false));
    const d = v.textos.dialogo;
    const respuesta = await v.pregunta(d.cambiosTitulo, d.cambios(ahora.name), [
      { id: "guardar", texto: d.guardar },
      { id: "descartar", texto: d.descartar },
      // El foco, donde no hace nada: un Intro de más no guarda ni descarta.
      { id: "cancelar", texto: d.cancelar, foco: true },
    ]);
    if (respuesta === "guardar") {
      if (!(await escribeArchivo())) return;
    } else if (respuesta !== "descartar") return;
    await accion(respuesta === "descartar");
  }

  const guarda = () => hace(async () => (await resuelto()) && escribeArchivo());
  const guardaComo = () => hace(async () => (await resuelto()) && preguntaRuta());

  /** Ofrece lo que quedó sin guardar en sesiones que ya no están. */
  const recupera = (oferta: Offer) =>
    hace(async () => {
      oferta.unreadable.forEach((frase) => v.avisa(frase, true));
      const d = v.textos.dialogo;
      let copias = oferta.copies;
      while (copias.length > 0) {
        const filas = copias.map((c) => ({
          texto: d.copia(c.name, c.path, new Date(c.modified).toLocaleString("es-ES")),
          botones: [
            { id: `si:${c.id}`, texto: d.recuperarSi },
            { id: `no:${c.id}`, texto: d.recuperarNo },
          ],
        }));
        const respuesta = await v.pregunta(d.recuperarTitulo, d.recuperar, [{ id: "luego", texto: d.despues }], filas);
        const [que, id] = respuesta?.split(/:(.*)/) ?? [];
        if (id && que === "si") return v.api.recover(id);
        if (!id || que !== "no") return;
        await v.api.discardRecovery(id);
        copias = copias.filter((c) => c.id !== id);
      }
    });

  /** Borra también copias: se dice antes. */
  const olvida = () =>
    hace(async () => {
      const d = v.textos.dialogo;
      const respuesta = await v.pregunta(d.olvidarTitulo, d.olvidar, [
        { id: "si", texto: d.olvidarSi },
        { id: "no", texto: d.cancelar },
      ]);
      if (respuesta === "si") await v.api.forgetRecent();
    });

  /** Que se ha exportado y, junto a ello, todo lo que se pierde. */
  const exporta = (hacer: () => Promise<string[] | null>) =>
    continua(async () => {
      const perdido = await hacer();
      if (perdido) v.avisa(v.textos.avisos.exportado, false, perdido);
    });

  const abre = (abrir: () => Promise<string[] | null>) =>
    hace(() =>
      protege(async () => {
        const notas = await abrir();
        if (!notas) return;
        v.borradores.descarta();
        v.reinicia();
        if (notas.length > 0) v.avisa(v.textos.avisos.abierto, false, notas);
      }),
    );

  // Dos peticiones de cerrar seguidas son una.
  let cerrando = false;
  async function cierra() {
    if (cerrando || preguntando) return;
    cerrando = true;
    try {
      await hace(async () => {
        const d = v.textos.dialogo;
        if (v.importando()) {
          const respuesta = await v.pregunta(d.importandoTitulo, d.importando, [
            { id: "seguir", texto: d.importandoSeguir },
            { id: "cerrar", texto: d.importandoCerrar },
          ]);
          if (respuesta !== "cerrar") return;
          // Antes de preguntar nada más: cancelada y acabada.
          if (await v.api.stopImport()) {
            const sigue = await v.pregunta(d.guardadaTitulo, d.guardada, [
              { id: "cerrar", texto: d.guardadaCerrar },
              { id: "no", texto: d.cancelar },
            ]);
            if (sigue !== "cerrar") return;
          }
        }
        await protege((descartar) => v.api.quit(descartar));
      });
    } finally {
      cerrando = false;
    }
  }

  /**
   * Abre un proyecto. Uno que quedó a medias solo se recupera si se acepta;
   * `null` si no se abre ninguno.
   */
  async function abreProyecto(abrir: () => Promise<Project | null>): Promise<Project | null> {
    try {
      return await abrir();
    } catch (error) {
      const { kind, message } = problema(error, v.textos);
      if (kind !== "interrupted") throw error;
      if (!(await preguntaRecuperar(message))) return null;
      return v.api.recoverProject(true);
    }
  }

  /** Como [`abreProyecto`], para lo que solo mira un proyecto sin abrirlo. */
  async function mirando<T>(mira: () => Promise<T>): Promise<T | null> {
    try {
      return await mira();
    } catch (error) {
      const { kind, message } = problema(error, v.textos);
      if (kind !== "interrupted") throw error;
      if (!(await preguntaRecuperar(message))) return null;
      await v.api.recoverProject(false);
      return mira();
    }
  }

  async function preguntaRecuperar(mensaje: string): Promise<boolean> {
    const d = v.textos.dialogo;
    const respuesta = await v.pregunta(d.aMediasTitulo, mensaje, [
      { id: "si", texto: d.recuperarSi },
      { id: "no", texto: d.cancelar },
    ]);
    return respuesta === "si";
  }

  /** Para lo que cambia lo que hay debajo del panel, o de tecla. */
  const continua = (accion: () => unknown) =>
    hace(async () => {
      if (await resuelto()) await accion();
    });

  return { guarda, guardaComo, abre, exporta, recupera, olvida, cierra, continua, hace, pregunta: v.pregunta, abreProyecto, preguntaRecuperar, mirando };
}

export function problema(error: unknown, textos: Textos): Problem {
  return typeof error === "object" && error !== null && "kind" in error
    ? (error as Problem)
    : { kind: "refused", message: textos.avisos.fallo(String(error)) };
}
