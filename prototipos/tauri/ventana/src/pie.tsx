import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import type { Pie as Medidas } from "./tipos";

export async function version(): Promise<string> {
  const datos = (navigator as any).userAgentData;
  if (!datos) return navigator.userAgent;
  const { fullVersionList } = await datos.getHighEntropyValues(["fullVersionList"]);
  return fullVersionList.map((m: any) => `${m.brand} ${m.version}`).join("; ");
}

/** El nombre corto del motor, de la cadena larga del navegador. */
const corto = (motor: string) =>
  motor.split("; ").find((m) => /WebView2|Edge/.test(m)) ?? motor.match(/AppleWebKit\/[\d.]+/)?.[0] ?? motor;

/** El mayor tiempo entre dos cuadros de los últimos 5 segundos. */
function usePeorCuadro() {
  const cuadros = useRef<{ cuando: number; dura: number }[]>([]);
  useEffect(() => {
    let antes: number | null = null;
    let pedido = 0;
    const cuadro = (ahora: number) => {
      if (antes !== null) cuadros.current.push({ cuando: ahora, dura: ahora - antes });
      antes = ahora;
      while (cuadros.current[0]?.cuando < ahora - 5000) cuadros.current.shift();
      pedido = requestAnimationFrame(cuadro);
    };
    pedido = requestAnimationFrame(cuadro);
    return () => cancelAnimationFrame(pedido);
  }, []);
  return () => (cuadros.current.length ? Math.max(...cuadros.current.map((c) => c.dura)) : null);
}

export function Pie({ visible }: { visible: boolean }) {
  const [medidas, poner] = useState<Medidas>();
  const [aviso, avisar] = useState("");
  const [aMano, mostrar] = useState("");
  const peor = usePeorCuadro();

  useEffect(() => {
    if (!visible) return;
    let cada = 0;
    // Dos cuadros: el primero ya se ha pintado.
    requestAnimationFrame(() => requestAnimationFrame(async () => {
      const v = await version();
      poner(await invoke<Medidas>("listo", { version: v }));
      cada = window.setInterval(async () => poner(await invoke<Medidas>("medidas", { version: v })), 5000);
    }));
    return () => clearInterval(cada);
  }, [visible]);

  const copiar = async () => {
    const texto = await invoke<string>("texto_medidas", {
      motor: corto(medidas!.motor),
      ventana: {
        peor_cuadro_ms: peor(),
        // La escala de Windows: píxeles físicos por píxel de la página.
        escala: window.devicePixelRatio,
        ancho: window.innerWidth,
        alto: window.innerHeight,
      },
    });
    try {
      await navigator.clipboard.writeText(texto);
      avisar("Copiadas");
      mostrar("");
    } catch {
      avisar("No se han podido copiar");
      mostrar(texto);
    }
    setTimeout(() => avisar(""), 3000);
  };

  return (
    <footer>
      {medidas ? (
        <>
          <span>Arranque {medidas.milisegundos} ms</span>
          <span>Memoria {medidas.megas} MB</span>
          <span className="ruta" title={medidas.motor}>Motor {corto(medidas.motor)} · {medidas.ruta}</span>
        </>
      ) : <span>Midiendo…</span>}
      <span role="status">{aviso}</span>
      <button onClick={copiar} disabled={!medidas}>Copiar medidas</button>
      {aMano && <textarea readOnly value={aMano} onFocus={(e) => e.target.select()} autoFocus onBlur={() => mostrar("")} />}
    </footer>
  );
}
