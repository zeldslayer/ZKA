import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import "./estilo.css";
import { Pie } from "./pie";
import { Tabla } from "./tabla";
import { Teclado, ZOOM } from "./teclado";
import type { Cifra, Orden, Pantalla, Resultados, Vista } from "./tipos";

function Ventana() {
  const [pantalla, poner] = useState<Pantalla>();
  const [giro, girar] = useState(0);
  const [zoom, ponerZoom] = useState(1);
  const [colores, colorear] = useState<"dedo" | "carga">("dedo");
  const [error, fallar] = useState("");
  const ultima = useRef(0);

  const pedir = useCallback(async (orden: Orden, grados: number) => {
    const esta = ++ultima.current;
    try {
      const respuesta = await invoke<Pantalla>("mesa", { orden, giro: grados });
      // Una respuesta atrasada no pisa a otra posterior.
      if (esta === ultima.current) poner(respuesta);
      fallar("");
    } catch (e) {
      fallar(String(e));
    }
  }, []);
  useEffect(() => { pedir({ que: "ver" }, giro); }, [giro, pedir]);
  const ordenar = (orden: Orden) => pedir(orden, giro);

  const vista = pantalla?.vista;
  return (
    <main>
      {vista && (
        <header>
          <label>Teclado
            <select value={vista.teclado} onChange={(e) => ordenar({ que: "teclado", teclado: e.target.value as Vista["teclado"] })}>
              <option value="iso">ISO</option><option value="ergodox">ErgoDox</option>
            </select>
          </label>
          <label>Capa
            <select value={vista.capa} onChange={(e) => ordenar({ que: "capa", capa: e.target.value as Vista["capa"] })}>
              <option value="base">Base</option><option value="numeros">Números</option>
            </select>
          </label>
          <label>Nivel
            <select value={vista.nivel} onChange={(e) => ordenar({ que: "nivel", nivel: e.target.value as Vista["nivel"] })}>
              <option value="normal">Normal</option><option value="shift">Mayús</option>
              <option value="altgr">AltGr</option><option value="shiftaltgr">Mayús + AltGr</option>
            </select>
          </label>
          <label>Colores
            <select value={colores} onChange={(e) => colorear(e.target.value as "dedo" | "carga")}>
              <option value="dedo">Por dedo</option><option value="carga">Por carga</option>
            </select>
          </label>
          <label>Zoom
            <input type="range" min={ZOOM.minimo * 100} max={ZOOM.maximo * 100} step={10} value={Math.round(zoom * 100)}
              onChange={(e) => ponerZoom(Number(e.target.value) / 100)} />
            <output>{Math.round(zoom * 100)} %</output>
          </label>
          <label>Giro
            <input type="range" min={0} max={30} value={giro} onChange={(e) => girar(Number(e.target.value))} />
            <output>{giro}°</output>
          </label>
          <span className="botones">
            <button disabled={!vista.puede_deshacer} onClick={() => ordenar({ que: "deshacer" })}>Deshacer</button>
            <button disabled={!vista.puede_rehacer} onClick={() => ordenar({ que: "rehacer" })}>Rehacer</button>
            <button onClick={() => ordenar({ que: "reiniciar" })}>Volver al principio</button>
          </span>
        </header>
      )}
      <div className="lienzo">
        {vista && <Teclado vista={vista} colores={colores} zoom={zoom} ponerZoom={ponerZoom}
          intercambiar={(a, b) => ordenar({ que: "cambiar", a, b })} />}
        {error && <p className="error" role="alert">{error}</p>}
      </div>
      {pantalla && <Cifras resultados={pantalla.resultados} />}
      <Tabla />
      <Tarea />
      <Pie visible={!!pantalla} />
    </main>
  );
}

function Fila({ nombre, cifra }: { nombre: string; cifra: Cifra | null }) {
  return (
    <tr>
      <th scope="row">{nombre}</th>
      <td>{cifra?.texto ?? "no disponible"}</td>
      <td className={cifra?.diferencia_texto === "0,00" ? "igual" : "cambia"}>{cifra?.diferencia_texto ?? "—"}</td>
    </tr>
  );
}

function Cifras({ resultados: r }: { resultados: Resultados }) {
  return (
    <aside aria-label="Resultados">
      <table>
        <thead><tr><th>Resultados</th><th /><th title="Puntos respecto al principio">Dif.</th></tr></thead>
        <tbody>
          <Fila nombre="SFB" cifra={r.sfb} />
          <Fila nombre="Alternancia" cifra={r.alternancia} />
          <Fila nombre="Cobertura" cifra={r.cobertura} />
        </tbody>
        <thead><tr><th>Carga por dedo</th><th /><th /></tr></thead>
        <tbody>{r.dedos.map((d) => <Fila key={d.dedo} nombre={d.nombre} cifra={d.cifra} />)}</tbody>
      </table>
      <p>Calculado en {r.milisegundos.toFixed(2).replace(".", ",")} ms</p>
    </aside>
  );
}

type Avance = { estado: "corriendo" | "terminada" | "cancelada"; progreso: number } | null;

function Tarea() {
  const [avance, poner] = useState<Avance>(null);
  const mandar = async (mando: "iniciar" | "cancelar" | "mirar") => poner(await invoke<Avance>("tarea", { mando }));
  const corre = avance?.estado === "corriendo";
  useEffect(() => {
    if (!corre) return;
    const cada = setInterval(() => mandar("mirar"), 100);
    return () => clearInterval(cada);
  }, [corre]);
  return (
    <section className="tarea" aria-label="Tarea larga">
      <strong>Tarea larga</strong>
      <button onClick={() => mandar("iniciar")} disabled={corre}>Iniciar</button>
      <progress max={1} value={avance?.progreso ?? 0} />
      <span>{avance ? `${Math.round(avance.progreso * 100)} % · ${avance.estado}` : "sin iniciar"}</span>
      <button onClick={() => mandar("cancelar")} disabled={!corre}>Cancelar</button>
    </section>
  );
}

createRoot(document.getElementById("raiz")!).render(<Ventana />);
