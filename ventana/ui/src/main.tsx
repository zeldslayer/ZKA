import { invoke } from "@tauri-apps/api/core";
const dice = (que: string) => void invoke("ERR " + que).catch(() => {});
addEventListener("error", (e) => dice(e.message));
addEventListener("unhandledrejection", (e) => dice("promesa " + JSON.stringify(e.reason)));
document.addEventListener("visibilitychange", () => dice("visibilidad " + document.visibilityState));
dice("js visible=" + document.visibilityState);
requestAnimationFrame(() => dice("fotograma"));
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App.tsx";
import "./estilo.css";

createRoot(document.getElementById("raiz")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
