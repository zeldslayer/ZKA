import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";

type Estado = { milisegundos: number; motor: string; procesos: { ruta: string; megas: number }[] };

async function version(): Promise<string> {
  const datos = (navigator as any).userAgentData;
  if (!datos) return navigator.userAgent;
  const { fullVersionList } = await datos.getHighEntropyValues(["fullVersionList"]);
  return fullVersionList.map((m: any) => `${m.brand} ${m.version}`).join("; ");
}

function Ventana() {
  const [estado, poner] = useState<Estado>();
  useEffect(() => {
    // Dos cuadros: el primero ya se ha pintado.
    requestAnimationFrame(() => requestAnimationFrame(async () => poner(await invoke("listo", { version: await version() }))));
  }, []);
  return <pre>{estado ? JSON.stringify(estado, null, 2) : "Arrancando…"}</pre>;
}

createRoot(document.getElementById("raiz")!).render(<Ventana />);
