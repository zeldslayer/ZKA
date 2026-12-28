# U7, parte B: tablas e informe

Estado: **sin revisar ni aceptar.** Autorizada por Q73. Encargo: `ENCARGO-U7.md`, «Tablas e informe» y «Escritura de archivos». Las partes A y C van aparte.

## Contrato

```
zka stats export OBJETIVO ARCHIVO [--format csv|tsv|html] [--literal]
    [--delimiter comma|semicolon] [--overwrite] [opciones de stats show salvo --plain]
```

- **Formato:** `--format` o la extensión (`.csv`, `.tsv`, `.html`, sin distinguir mayúsculas).
- **Cifras:** la consulta, el orden y el redondeo son los de `stats show`.
- **Familias:** sin `--family`, todas las contadas, en orden `n1`, `n2`, `n3`, `sD`. `--limit` y `--offset` se aplican a cada familia.
- **Salida:** nada en la salida estándar. El canal de errores dice el archivo, el objetivo, las familias y que los n-gramas pueden revelar partes de los textos.

### CSV y TSV

UTF-8 con marca inicial y líneas CRLF. CSV con comillas de RFC 4180; TSV sin comillas. Encabezado:

```
family,pattern,count,windows,share_percent,per_100_graphemes
```

Las mezclas dejan vacíos `count` y `windows`. Un positivo que redondea a cero es `<0.00000001`. Con `--delimiter semicolon`, separador `;` y coma decimal.

### Escape del patrón y cómo revertirlo

**Protegido (por defecto).** `«` + la notación de `stats show --plain` + `»`. Los grafemas van separados por un espacio, y dentro de ellos la barra invertida, el espacio, los controles y los invisibles van como `\u{hex}`. Para revertirlo:

1. Deshacer las comillas de RFC 4180 (solo CSV).
2. Quitar el primer `«` y el último `»`.
3. Partir por el espacio: cada parte es un grafema.
4. En cada parte, sustituir `\u{hex}` por su punto de código. No queda ninguna otra barra invertida.

**`--literal`.** En vez de `pattern`, `grapheme_1,grapheme_2,grapheme_3`; las que sobran quedan vacías. En CSV van los caracteres tal cual, con las comillas de RFC 4180. En TSV, tabulador, LF, CR y `\` van como `\t`, `\n`, `\r`, `\\`; se revierte leyendo de izquierda a derecha cada `\` con el carácter siguiente. El programa avisa de que no se abra directamente en una hoja de cálculo.

### HTML

Un solo archivo, sin `script`, enlaces, imágenes ni fuentes, con la política `default-src 'none'; style-src 'unsafe-inline'`. Sin fecha ni rutas: dos exportaciones de lo mismo dan los mismos bytes. Todo dato pasa por el escape de HTML (`&`, `<`, `>`, `"`, `'`); lo oculto se ve como en `stats show` (`␠`, `[U+00A0]`). Cada patrón va en `<bdi>`.

Contiene objetivo y versión, documentos, grafemas, reglas, familias contadas, componentes y pesos si es compuesto, incertidumbre, advertencias, una frase por columna, orden, selección aplicada, una tabla por familia (100 filas salvo `--limit`) y la versión del programa. Los números siguen `--lang`, `--decimals` y `--decimal-separator`.

## Escritura de archivos

`src/bin/zka/safe_write.rs`: se escribe en `.zka-PID-N.tmp` junto al destino, se sincroniza, se cierra y se renombra. Si el destino existe, código 6 salvo `--overwrite`. Si algo falla, el destino queda como estaba y el temporal se borra. Sin `--overwrite`, el nombre se reserva creando un archivo vacío justo antes de renombrar, para no pisar uno creado mientras tanto.

## Decisiones que el encargo no cubría

- El destino no puede ser el proyecto abierto, ni con `--overwrite` (código 6).
- Sin `--family`, `--pattern` se busca en las familias de su longitud. Si ninguna la tiene, código 3. Las que no lo han observado dan una fila con 0.
- `--decimal-separator` solo vale para HTML; `--literal` y `--delimiter`, solo donde dice el contrato. Si no, código 2.
- En un compuesto, las familias son las que cuentan todos los que intervienen.
- El informe dice las reglas una vez si todos los componentes tienen las mismas; si no, las de cada uno.
- El informe lista todas las familias contadas, aunque `--family` muestre una.

## Límites

- Una interrupción brusca (corte de luz, proceso matado) puede dejar el temporal; y, sin `--overwrite`, en el instante de renombrar, un destino vacío.
- El proyecto se reconoce por su ruta canónica: un enlace duro a él no se detecta.
- `--limit 0` en HTML con muchos patrones da un archivo que un navegador, sobre todo en un móvil, puede no abrir: 600.000 trigramas son 107 MB. El CSV equivalente, 31 MB.
- Memoria: la de `stats show` (200 MiB en ambos con 600.000 trigramas distintos, Linux, `release`).
- Los patrones de escritura de derecha a izquierda se muestran en su dirección natural. Una marca combinante suelta puede dibujarse pegada a la celda.
- Una hoja de cálculo puede convertir las columnas numéricas o mostrar `<0.00000001` como texto.
- Probado en Linux; en Windows, solo lo que diga CI. Excel no se ha probado.
