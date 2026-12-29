import { useEffect, useState } from "react";
import { temas, type Tema } from "./colores.ts";

const oscuro = window.matchMedia("(prefers-color-scheme: dark)");

/** El tema sigue al sistema, y sus colores quedan como variables de CSS. */
export function useTema(): Tema {
  const [tema, setTema] = useState<Tema>(oscuro.matches ? "oscuro" : "claro");
  useEffect(() => {
    const cambia = () => setTema(oscuro.matches ? "oscuro" : "claro");
    oscuro.addEventListener("change", cambia);
    return () => oscuro.removeEventListener("change", cambia);
  }, []);
  useEffect(() => {
    const raiz = document.documentElement;
    for (const [nombre, color] of Object.entries(temas[tema])) {
      raiz.style.setProperty(`--${nombre}`, color);
    }
    raiz.style.colorScheme = tema === "oscuro" ? "dark" : "light";
  }, [tema]);
  return tema;
}
