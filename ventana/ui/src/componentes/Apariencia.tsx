import { LETRAS, type Letra } from "../letra.ts";
import type { Textos } from "../textos/es.ts";
import { Menu } from "./Menu.tsx";

/** El menú de cómo se ve la ventana. */
export function Apariencia(props: { letra: Letra; textos: Textos["apariencia"]; alElegir: (letra: Letra) => void }) {
  const t = props.textos;
  return (
    <Menu titulo={t.titulo}>
      {() => (
        <fieldset>
          <legend>{t.letra}</legend>
          {LETRAS.map((letra) => (
            <label key={letra}>
              <input type="radio" name="letra" checked={props.letra === letra} onChange={() => props.alElegir(letra)} />
              {t.letras[letra]}
            </label>
          ))}
        </fieldset>
      )}
    </Menu>
  );
}
