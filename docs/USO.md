# Uso de `zka`

Guía para importar textos, ver su estadística, compararlos y mezclarlos.

Cuatro palabras: un **grafema** es lo que ves como un carácter (`á` es uno, el espacio es otro); un **patrón** es el grafema o la combinación que se cuenta; una **ventana** es cada posición del texto donde cabe un patrón; y **«por 100 grafemas»** es cuántas veces aparece por cada cien grafemas de texto.

## Preparar (Windows)

1. En GitHub, con tu sesión iniciada: repositorio ZKA → **Actions** → **Ejecutable** → la ejecución más reciente en verde → **Artifacts** → `zka-windows`. GitHub lo borra a los 90 días; se puede volver a generar.
2. Haz clic derecho en el `.zip` → **Extraer todo**, en una carpeta tuya, por ejemplo `Documentos\ZKA`. No hay que instalar nada.
3. Abre esa carpeta, haz clic derecho en un hueco vacío → **Abrir en Terminal** (o escribe `powershell` en la barra de la ruta) y ejecuta:

```powershell
Unblock-File .\zka.exe
Set-Alias zka "$PWD\zka.exe"
```

La primera línea evita el aviso de Windows por no estar firmado; hace falta una sola vez. La segunda permite escribir `zka` desde cualquier carpeta, y vale solo para esa ventana: repítela al abrir otra.

Tu trabajo (el «proyecto») se guarda junto a `zka.exe`, en `zka-project.zka`. Para usar una versión nueva, sustituye solo `zka.exe`. Si la carpeta está dentro de OneDrive, el proyecto también se sincroniza.

## Textos de ejemplo

Para obtener las mismas cifras que aquí, ve a una carpeta vacía (`cd "ruta"`) y crea estos textos. Con los tuyos, sáltate este paso y cambia los nombres.

```powershell
New-Item -ItemType Directory -Force "mis textos\diario"
Set-Content -Path "mis textos\diario\lunes.txt" -Encoding utf8 -NoNewline -Value "Hoy he probado el teclado nuevo. La mesa está más ordenada."
Set-Content -Path "mis textos\diario\martes.txt" -Encoding utf8 -NoNewline -Value "Mañana practicaré otra vez, sin mirar las teclas."
Set-Content -Path "mis textos\notas.txt" -Encoding utf8 -Value "comprar café", "llamar a Ana", "revisar el informe", "pagar la luz"
Set-Content -Path "mis textos\cartas.txt" -Encoding utf8 -NoNewline -Value "Querida Marta: gracias por tu carta."
```

## Importar

```powershell
zka corpus import diario "mis textos\diario"
zka corpus import notas "mis textos\notas.txt" --lines
zka corpus list
```

```text
nombre  versión  documentos  grafemas
diario        1           2       108
notas         1           4        54
```

- `diario` y `notas` son los nombres que eliges para cada **corpus** (conjunto de textos). Un nombre no puede acabar en `@` y cifras ni empezar por `compose:`, `corpus:` o `external:`.
- Una carpeta equivale a sus archivos `.txt`; cada archivo es un documento. Con `--lines`, cada línea es un documento.
- Los avisos («muestra pequeña», por ejemplo) no impiden nada: advierten de que con tan poco texto las cifras dicen poco.
- Se cuentan letras, parejas, tríos y pares separados por un carácter. Para elegirlo, `--families n1+n2+n3+s1` (con `+`, porque PowerShell parte las comas).

### Si un archivo da «secuencia no válida»

Los textos deben estar en UTF-8 (lo normal en el Bloc de notas). Si uno antiguo da ese error, no uses `--encoding windows-1252` para todo, porque estropearía las tildes de los demás. Saca de la carpeta el archivo que señala el error, impórtalo aparte y añade después el resto. Por ejemplo, si el señalado fuera `viejo.txt`, ya movido a `mis textos`:

```powershell
# zka corpus import antiguo "mis textos\viejo.txt" --encoding windows-1252
# zka corpus add antiguo "mis textos\diario"
```

(Quita el `#` para ejecutarlas. Con los textos de ejemplo no hace falta.)

## Ver

```powershell
zka profile show diario
zka stats show diario --family n2 --limit 5 --decimals 2
zka stats show diario --pattern "á"
zka stats show diario --limit 5 --decimals 2
```

`profile show` dice de qué está hecho el corpus y en qué grupos (pliegues) se repartiría para validar un teclado con textos que no se usaron para crearlo; `--folds N` cambia cuántos. `stats show` da las frecuencias: `n1` letras sueltas (lo que sale si no dices nada), `n2` parejas, `n3` tríos, `s1` pares separados por un carácter. `␠` es el espacio. Sin `--limit` salen 20 filas; `--limit 0`, todas. Con `--plain` (columnas separadas por tabuladores, para otro programa) salen todas.

La última orden muestra:

```text
diario@1 · n1 · ventanas 108 · patrones distintos 28 · mostrados 5 de 28
patrón  conteo      %  por 100 grafemas
␠           17  15,74             15,74
a           15  13,89             13,89
e            9   8,33              8,33
o            7   6,48              6,48
r            7   6,48              6,48
```

## Comparar

```powershell
zka stats compare diario notas --limit 5 --decimals 2
```

```text
A: diario@1 · B: notas@1 · n1 · mostrados 5 de 31
patrón  % en A  % en B  diferencia B−A (puntos)
r         6,48   12,96                    +6,48
l         3,70    9,26                    +5,56
a        13,89   18,52                    +4,63
t         4,63       0                    -4,63
d         3,70       0                    -3,70
```

La última columna es el porcentaje del segundo (`notas`) menos el del primero (`diario`), en puntos. Salen primero las mayores diferencias.

## Mezclar

```powershell
zka compose mix mezcla diario=70 notas=30
zka compose list
zka stats show compose:mezcla --limit 5 --decimals 2
```

La última orden muestra:

```text
compose:mezcla@1 · n1 · ventanas — · patrones distintos 31 · mostrados 5 de 31
patrón  conteo      %  por 100 grafemas
a            —  15,28             15,28
␠            —  14,91             14,91
r            —   8,43              8,43
e            —   7,50              7,50
o            —   5,65              5,65
```

La mezcla da a `diario` un peso de 70 y a `notas` de 30, sea cual sea el tamaño de cada uno. No tiene conteos (salen como `—`). Se escribe `compose:mezcla` para distinguirla de un corpus. Un peso con decimales se escribe con punto (`notas=0.5`), porque PowerShell parte la coma.

## Añadir textos después

```powershell
zka corpus add diario "mis textos\cartas.txt"
zka corpus list
```

```text
nombre  versión  documentos  grafemas
diario        1           2       108
diario        2           3       144
notas         1           4        54
```

No borra la versión anterior: crea la 2. Sin indicar versión, `diario` es ya la 2; la mezcla sigue usando la 1, con la que se hizo. No añadas a un corpus textos que ya estén en otro con el que lo vayas a comparar o mezclar.

## Guardar una copia y borrar

```powershell
zka project verify
zka project backup copia.zka
zka --project copia.zka corpus list
zka corpus delete notas@1
```

La segunda orden guarda una copia en la carpeta donde estés, y la tercera la abre: `--project copia.zka` vale delante de cualquier orden. La última **no borra**: explica qué borraría.

```text
zka: se borraría notas@1 (documentos: 4, grafemas: 54); para borrarlo, añade --yes
```

Se borra añadiendo `--yes`. Una versión que use una mezcla no se puede borrar mientras exista la mezcla (`zka compose delete mezcla@1 --yes`).

## Exportar e importar

Sigue en la misma carpeta, después de los ejemplos anteriores. Las exportaciones crean archivos nuevos y no reemplazan uno que ya exista salvo que añadas `--overwrite`.

Lo exportado no lleva los textos, pero **los n-gramas pueden revelar partes de ellos**: mira qué envías y a quién.

### Informe y hojas de cálculo

```powershell
zka stats export diario informe.html
zka stats export diario diario-punto.csv --delimiter semicolon --decimal-separator point
zka stats export diario diario-coma.csv --delimiter semicolon
zka stats export diario diario.csv
```

`informe.html` se abre con el navegador, también en el móvil.

Para Excel, el archivo tiene que usar los mismos separadores que tu Windows. Esta orden los dice, primero el de listas y después el decimal:

```powershell
(Get-Culture).TextInfo.ListSeparator + "  " + (Get-Culture).NumberFormat.NumberDecimalSeparator
```

| Sale | Abre | Habitual en |
|---|---|---|
| `;  .` | `diario-punto.csv` | Perú |
| `;  ,` | `diario-coma.csv` | España |
| `,  .` | `diario.csv` | Estados Unidos y México |

**Comprueba siempre un porcentaje** contra `zka stats show diario`: con el decimal equivocado, Excel lee 15,74 % como un número enorme y no avisa. Los patrones van entre `«»` para que Excel no los tome por fórmulas o fechas.

### Llevar un corpus a otro proyecto

```powershell
zka profile export diario diario.json
zka --project otro.zka profile import diario.json
zka --project otro.zka corpus list
```

`diario.json` lleva los conteos de la última versión de `diario`, no los textos ni, salvo que pidas `--with-fingerprints`, las huellas de los documentos. Vale también con `compose:mezcla`.

### Respaldar y restaurar el proyecto entero

```powershell
zka project export respaldo.zip
zka --project restaurado.zka project import respaldo.zip
zka --project restaurado.zka corpus list
```

La restauración crea un proyecto nuevo: el archivo de `--project` no debe existir.

### Importar una tabla de frecuencias ajena

```powershell
Set-Content -Path ajena.csv -Encoding utf8 -Value "pattern;share_percent", "e;12,5", "t;9,1", "a;11"
zka stats import ajena ajena.csv --source "Tabla inventada para la guía"
zka stats list
zka stats compare diario external:ajena --limit 5 --decimals 2
```

La última orden muestra:

```text
A: diario@2 · B: external:ajena@1 · n1 · mostrados 5 de 31
external:ajena@1: estadística externa · cobertura: 32,60 %
patrón  % en A  % en B  diferencia B−A (puntos)
e         6,94   12,50                    +5,56
a        15,28   11,00                    -4,28
t         5,56    9,10                    +3,54
␠        15,28       —                        —
,         0,69       —                        —
```

Se escribe `external:ajena` para distinguirla de un corpus. **`—` significa «no disponible», no cero**: la tabla solo trae tres letras. Si sabes que lo que no aparece vale 0, añade `--complete` al importar. La **cobertura** es qué parte del total suman las filas de la tabla. Con conteos en vez de porcentajes se usa `--values counts` y, si conoces el total, `--total`. Pon en `--source` de dónde sale la tabla y su licencia.

Un proyecto hecho con una versión anterior de `zka` se actualiza solo al abrirlo, y el programa lo dice; después la versión anterior ya no lo abre.

## Teclados

Cada teclado es un archivo `.json` con su forma, qué dedo pulsa cada tecla y qué hace. Es aparte del proyecto: `zka project export` no lo incluye.

```powershell
zka keyboard presets
```

```text
nombre     teclas  desplazamiento  partido    letras
ansi           61           filas       no        us
iso            62           filas       no   spanish
jis            65           filas       no  japanese
corne          42        columnas       sí   spanish
sofle          58        columnas       sí   spanish
ferris         34        columnas       sí   spanish
ergodox        76        columnas       sí   spanish
ortho4x12      48         ninguno       no   spanish
```

Crea uno ISO con letras de España y míralo:

```powershell
zka keyboard new mio.json --preset iso
zka keyboard show mio.json
```

```text
creado: mio.json (iso, 62 teclas, letras spanish)
nombre: iso
teclas: 62
desplazamiento: filas
partido: no

º 1 2 3 4 5 6 7 8 9 0 ' ¡ ‹Backspace›
‹Tab› q w e r t y u i o p ‹` muerta› +
‹Caps› a s d f g h j k l ñ ‹´ muerta› ç ‹Enter›
‹Shift› < z x c v b n m , . - ‹Shift›
‹Ctrl› ‹Win› ‹Alt› ␠ ‹AltGr› ‹Win› ‹Menu› ‹Ctrl›

tecla        letra       Shift       AltGr  Shift+AltGr   dedo  reposo       x    y
E00              º           ª           \            ·     LP       ·     0,5  0,5
E01              1           !           |            ·     LP       ·     1,5  0,5
D03              e           E           €            ·     LM       ·       4  1,5
D11     ‹` muerta›  ‹^ muerta›           [            ·     RP       ·      12  1,5
C01              a           A           ·            ·     LP      LP    2,25  2,5
B99        ‹Shift›           ·           ·            ·     LP       ·   0,625  3,5
```

(Aquí se han dejado solo algunas filas de la tabla.) Cada tecla puede hacer cuatro cosas: sola, con Shift, con AltGr y con los dos; `·` es nada. La mayúscula de una letra sale sola en Shift. `‹´ muerta›` es una tecla muerta; las otras cosas entre `‹ ›` son funciones (`Shift`, `AltGr`, `Caps`, `Enter`, una capa) o rótulos que no hacen nada (`Tab`, `Ctrl`). `␠` es el espacio.

Para cambiarlo, una tecla se nombra por su id (`C01`) o por lo que escribe (`a`):

```powershell
zka keyboard swap mio.json q w
zka keyboard finger mio.json a LR --rest
zka keyboard set mio.json E05 --dead "¨" --level altgr
zka keyboard set mio.json A01 --hold-layer flechas
zka keyboard set mio.json D01 "←" --layer flechas
```

```text
intercambiado: D01 w, D02 q
cambiado: C01 LR
aviso: C01 deja de ser el reposo de: LP
aviso: C02 deja de ser el reposo de: LR
cambiado: E05 (altgr) ‹¨ muerta›
cambiado: A01 ‹flechas›
capa creada: flechas
cambiado: D01 (flechas) ←
```

- `zka keyboard set mio.json C10 U+00F1` pone una letra; con `--label Fn`, un rótulo; con `--dead`, una tecla muerta; con `--function shift|altgr|caps|enter`, una función; con `--hold-layer NOMBRE`, la tecla que se mantiene para una capa, y con `--clear` deja el sitio vacío.
- `--level plain|shift|altgr|shift-altgr` dice el nivel y `--layer NOMBRE`, la capa (hasta 8; el nombre, con `a-z`, `0-9`, `_` y `-`).
- `Shift`, `AltGr`, `Caps` y las capas ocupan la tecla entera: vacía antes lo que tenga en otros niveles y capas. `Enter` va en cualquier sitio.
- `swap` intercambia los cuatro niveles de la base; con `--layer`, los de una capa, y con `--level`, uno solo.
- En PowerShell, los signos van entre comillas (`"<"`) o como código (`U+003C`). La barra espaciadora es `A03` o `" "`. En la tabla, `RT+LT` indica que los dos pulgares comparten la tecla. Los dedos son `LP LR LM LI LT RT RI RM RR RP` (izquierda `L`, derecha `R`; del meñique `P` al pulgar `T`).

Los teclados pequeños llevan cifras y signos en una capa `signos`, que `show` muestra aparte:

```powershell
zka keyboard new corne.json --preset corne
zka keyboard show corne.json
```

```text
creado: corne.json (corne, 42 teclas, letras spanish)
aviso: sin sitio: ‹~ muerta›
```

```text
capa signos

1 2 3 4 5 6 7 8 9 0
@ # € % & / ( ) = +
< [ ] * " ' ¿ ? ¡ !

tecla  letra  Shift  AltGr  Shift+AltGr
D01        1      ·      ·            ·
D02        2      ·      ·            ·
D03        3      ·      ·            ·
D04        4      ·      ·            ·
```

(De la segunda salida se ha dejado solo el principio de la capa.) «Sin sitio» es lo que el teclado clásico de ese idioma escribe y este no tiene en ninguna parte.

Dibujos y KLE:

```powershell
zka keyboard export corne.json corne.svg --with-fingers
zka keyboard export corne.json signos.svg --layer signos
zka keyboard export mio.json kle.json
zka keyboard import kle.json vuelta.json
```

```text
exportado: corne.svg
exportado: signos.svg
exportado: kle.json
aviso: KLE no guarda los dedos, los reposos ni el pulgar compartido
aviso: las capas no caben en KLE; --layer exporta una: flechas
importado: vuelta.json (teclas: 62, letras: 49, rótulos: 8, funciones: 5, adornos: 0, fantasmas: 0, leyendas no conservadas: 0)
aviso: faltan los dedos y los reposos, que se asignan con zka keyboard finger
```

El `.svg` se abre con el navegador: en el centro, lo que la tecla escribe sola; en las esquinas, Shift (arriba a la izquierda), Shift+AltGr (arriba a la derecha) y AltGr (abajo a la derecha). El `.json` exportado se sube como archivo en keyboard-layout-editor.com (no se pega). De ahí se importa el archivo descargado o los datos de «Raw data».

Al volver de KLE se pierde algo: una tecla muerta vuelve como letra, y la tecla de una capa, como rótulo; una mayúscula sola pasa a minúscula. Además, los niveles solo se reconocen si la tecla lleva algo en su sitio normal y en Shift. Un rótulo `Shift`, `Enter`, `Intro`, `Return`, `AltGr`, `Caps`, `Caps Lock` o `Bloq Mayús` pasa a función.

Un teclado guardado con la versión anterior se sigue abriendo; al cambiarlo se guarda con el formato nuevo. Sus rótulos `Shift`, `Enter`, `AltGr` y `Caps` no hacen nada hasta ponerlos como función con `--function`, y `show` lo avisa.

## Ayuda

`zka --help` lista todas las órdenes y opciones, y `zka stats` (o `corpus`, `compose`…) las de un grupo. Con `--lang en`, en inglés.

## Construirlo tú mismo (opcional)

Con [Rust](https://rustup.rs) y las Build Tools de C++ de Visual Studio (la carga «Desarrollo para el escritorio con C++»), en la carpeta del código: `cargo build --release --bin zka`. Queda en `target\release\zka.exe`; cópialo a otra carpeta, porque `target` se borra al limpiar.
