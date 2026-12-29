/** Lo que la ventana hace en varios pasos. */
import type { Api, Problem } from "./api.ts";
import type { Borrador, Borradores } from "./borradores.ts";
import type { Textos } from "./textos/es.ts";

export interface Ventana {
  api: Api;
  borradores: Borradores;
  textos: Textos;
  pregunta: (titulo: string, mensaje: string, botones: { id: string; texto: string }[]) => Promise<string | null>;
  avisa: (texto: string, error?: boolean) => void;
  /** Lleva el foco al campo rechazado y dice por qué. */
  ensena: (rechazado: Borrador) => void;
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
      { id: "cancelar", texto: d.cancelar },
    ]);
    if (respuesta === "guardar") {
      if (!(await escribeArchivo())) return;
    } else if (respuesta !== "descartar") return;
    await accion(respuesta === "descartar");
  }

  const guarda = () => hace(async () => (await resuelto()) && escribeArchivo());
  const guardaComo = () => hace(async () => (await resuelto()) && preguntaRuta());

  const abre = (abrir: () => Promise<string[] | null>) =>
    hace(() =>
      protege(async () => {
        const notas = await abrir();
        if (!notas) return;
        v.borradores.descarta();
        v.reinicia();
        notas.forEach((nota) => v.avisa(nota));
      }),
    );

  // Dos peticiones de cerrar seguidas son una.
  let cerrando = false;
  async function cierra() {
    if (cerrando || preguntando) return;
    cerrando = true;
    try {
      await hace(() => protege((descartar) => v.api.quit(descartar)));
    } finally {
      cerrando = false;
    }
  }

  /** Para lo que cambia lo que hay debajo del panel, o de tecla. */
  const continua = (accion: () => unknown) =>
    hace(async () => {
      if (await resuelto()) await accion();
    });

  return { guarda, guardaComo, abre, cierra, continua, hace, pregunta: v.pregunta };
}

export function problema(error: unknown, textos: Textos): Problem {
  return typeof error === "object" && error !== null && "kind" in error
    ? (error as Problem)
    : { kind: "refused", message: textos.avisos.fallo(String(error)) };
}
