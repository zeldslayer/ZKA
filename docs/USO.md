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

Cada teclado es un archivo `.json` con su forma, qué dedo pulsa cada tecla y qué hace. Es aparte del proyecto: `zka project export` no lo incluye. Solo [`keyboard analyze`](#analizar-un-teclado) lee además un texto del proyecto.

```powershell
zka keyboard presets
```

```text
nombre     teclas  desplazamiento  partido     letras           tamaños
ansi           61           filas       no         us  60 65 75 tkl 100
iso            62           filas       no    spanish  60 65 75 tkl 100
abnt2          63           filas       no  brazilian        60 tkl 100
jis            65           filas       no   japanese                60
corne          42        columnas       sí    spanish                60
sofle          58        columnas       sí    spanish                60
ferris         34        columnas       sí    spanish                60
ergodox        76        columnas       sí    spanish                60
ortho4x12      48         ninguno       no    spanish                60
```

### Distribuciones y tamaños

```powershell
zka keyboard layouts
zka keyboard layouts "dvorak latam"
zka keyboard new tkl.json --preset iso --size tkl --letters colemak-latam
```

`layouts` lista las distribuciones (lo que va en `--letters`), para qué idioma es cada una y en qué teclados cabe; con un texto, solo las que lo contienen, con o sin tildes. No todas caben en todos: `maltron`, por ejemplo, pide teclas de pulgar. `--size` añade la fila de funciones, la navegación y, en `100`, el teclado numérico; sin ella, 60. Una tecla es del numérico si su id empieza por `NUM`.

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
E00              º           ª           \           --     LP      --     0,5  0,5
E01              1           !           |           --     LP      --     1,5  0,5
D03              e           E           €           --     LM      --       4  1,5
D11     ‹` muerta›  ‹^ muerta›           [           --     RP      --      12  1,5
C01              a           A          --           --     LP      LP    2,25  2,5
B99        ‹Shift›          --          --           --     LP      --   0,625  3,5
```

(Aquí se han dejado solo algunas filas de la tabla.) Cada tecla puede hacer cuatro cosas: sola, con Shift, con AltGr y con los dos; `--` es nada (`·` es un carácter, el que escribe Shift+3 en España). La mayúscula de una letra sale sola en Shift. `‹´ muerta›` es una tecla muerta; las otras cosas entre `‹ ›` son funciones (`Shift`, `AltGr`, `Caps`, `Enter`, una capa) o rótulos que no hacen nada (`Tab`, `Ctrl`). `␠` es el espacio.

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
- `swap` intercambia los cuatro niveles de la base; con `--layer`, los de una capa que exista, y con `--level`, uno solo: en `shift` y `shift-altgr`, lo que cada tecla hace ahí, también si es su mayúscula.
- En PowerShell, los signos van entre comillas (`"<"`) o como código (`U+003C`). La barra espaciadora es `A03` o `" "`. En la tabla, `LT+RT` indica que la pulsan los dos pulgares, mitad y mitad, como la barra de ISO, ANSI y JIS; `zka keyboard finger mio.json A03 RT` la deja solo al derecho y `LT+RT`, a los dos (con `--rest`, además reposan en ella). Los dedos son `LP LR LM LI LT RT RI RM RR RP` (izquierda `L`, derecha `R`; del meñique `P` al pulgar `T`).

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
D01        1     --     --           --
D02        2     --     --           --
D03        3     --     --           --
D04        4     --     --           --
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
aviso: KLE no conserva las teclas muertas, que vuelven como letras: E04 E05 D11 C11
aviso: KLE no conserva qué tecla activa cada capa; vuelve como rótulo en: A01
importado: vuelta.json (teclas: 62, letras: 49, rótulos: 8, funciones: 5, adornos: 0, fantasmas: 0, leyendas no conservadas: 0)
aviso: faltan los dedos y los reposos, que se asignan con zka keyboard finger
```

El `.svg` se abre con el navegador: en el centro, lo que la tecla escribe sola; en las esquinas, Shift (arriba a la izquierda), Shift+AltGr (arriba a la derecha) y AltGr (abajo a la derecha). El `.json` exportado se sube como archivo en keyboard-layout-editor.com (no se pega). De ahí se importa el archivo descargado o los datos de «Raw data».

Al volver de KLE se pierde algo, y `export` avisa de lo que haya: una tecla muerta vuelve como letra, y la tecla de una capa, como rótulo; una mayúscula sola pasa a minúscula. Además, los niveles solo se reconocen si la tecla lleva algo en su sitio normal y en Shift. Un rótulo `Shift`, `Enter`, `Intro`, `Return`, `AltGr`, `Caps`, `Caps Lock` o `Bloq Mayús` pasa a función. También se pierde qué teclas son del numérico: en `zka` lo es la que tiene un id que empieza por `NUM`, y KLE no guarda los ids. Si al importar hay cifras repetidas, el aviso lo dice.

Un teclado guardado con la versión anterior se sigue abriendo; al cambiarlo se guarda con el formato nuevo, y se avisa de que un `zka` anterior ya no lo abrirá. Un rótulo `Shift`, `Enter`, `AltGr` o `Caps` no hace nada: si ninguna tecla tiene esa función, `show` y `analyze` lo avisan, y se pone con `set --function`.

## Analizar un teclado

`keyboard analyze` dice cómo se escribiría un texto del proyecto en un teclado. No cambia ni el teclado ni el proyecto, y no dice si un teclado es mejor que otro: da cifras, con los límites que se explican al final.

```powershell
zka keyboard new analisis.json --preset iso
zka corpus text frase "La OTAN y la ONU firmaron en ESPAÑA."
zka keyboard analyze analisis.json frase
```

Primero dice qué se ha analizado, cuánto del texto se puede escribir y cómo se reparten las pulsaciones:

```text
Análisis de teclado
Supuestos: Shift en cada carácter que lo necesita, un dedo fijo por tecla (las que comparten los pulgares, a medias) y un orden de los modificadores convenido.
Teclado          iso (analisis.json)
Texto                        frase@1
Reglas                       ninguna
Ámbito               todo lo escrito
Pulgares                   incluidos
Shift preferido    la mano contraria
Bloq Mayús                 no se usa
Unicode                       18.0.0

Cobertura
Medida               Cuántos         %
Grafemas escritos   36 de 36  100,00 %
Grafemas distintos  22 de 22  100,00 %
De todo lo contado  36 de 36  100,00 %

Lo que no se puede escribir (los diez más frecuentes)
nada

Carga por dedo y mano
Dedo o mano                              Pulsaciones         %
Meñique izquierdo (LP)                            14   28,00 %
Anular izquierdo (LR)                              1    2,00 %
Medio izquierdo (LM)                               2    4,00 %
Índice izquierdo (LI)                              4    8,00 %
Pulgar izquierdo (LT)                            3,5    7,00 %
Pulgar derecho (RT)                              3,5    7,00 %
Índice derecho (RI)                                7   14,00 %
Medio derecho (RM)                                 1    2,00 %
Anular derecho (RR)                                6   12,00 %
Meñique derecho (RP)                               8   16,00 %
Mano izquierda, con pulgar (equilibrio)         24,5   49,00 %
Mano derecha, con pulgar (equilibrio)           25,5   51,00 %
Mano izquierda, sin pulgares                      21   48,84 %
Mano derecha, sin pulgares                        22   51,16 %
Los dos pulgares                                   7   14,00 %
Total                                             50  100,00 %
Pulsaciones por carácter                        1,39
```

«Reglas» son las del corpus: lo que quiten del texto no está en ninguna cifra. «Equilibrio» marca el reparto entre manos que corresponde a la política de pulgares: con ellos, o sin ellos con `--thumbs exclude`.

Si algo no se puede escribir, se dice cuánto pesa y por qué. Con un texto que lleve `¤` y `∑`:

```text
Lo que no se puede escribir (los diez más frecuentes)
Grafema  Veces  % de lo contado                Por qué
¤            2          13,33 %  no está en el teclado
∑            1           6,67 %  no está en el teclado
```

Las otras causas son: en una tecla sin dedo, en una capa que nada activa, falta Shift o AltGr, los dedos chocan, o por `--key`.

Después vienen las métricas, cada sigla con su nombre (aquí, algunas):

```text
Métricas
Métrica                                           Veces        %  Por 1000 grafemas
SFB: mismo dedo, otra tecla, seguidas                 4   8,16 %             111,11
LSB: estiramiento lateral, desde 1 u                  2   4,08 %              55,56
SKB: la misma tecla dos veces seguidas                0      0 %                  0
SFS a 1: mismo dedo y tecla, con 1 en medio           5  10,42 %             138,89
SFS a 1: mismo dedo, otra tecla, con 1 en medio       6  12,50 %             166,67
ALT: cambio de mano                                  34  69,39 %             944,44
Misma mano dos veces                                 15  30,61 %             416,67
```

Y al final, los tres modos de Shift comparados, las mayúsculas seguidas, las cifras según el pulgar y los avisos:

```text
Modos de Shift
Medida                        contraria  izquierdo  derecho
SFB                              8,16 %     8,16 %   6,12 %
ALT                             69,39 %    63,27 %  55,10 %
Meñique izquierdo               28,00 %    34,00 %  16,00 %
Meñique derecho                 16,00 %    10,00 %  28,00 %
Pulsaciones por carácter           1,39       1,39     1,39
Veces sin el Shift preferido          0          3        2

Mayúsculas seguidas
Medida                  Veces
Mayúsculas                 14
En rachas de dos o más     13
Rachas                      3

Según el pulgar
Medida                                            Los dos  Izquierdo   Derecho
Cobertura                                        100,00 %   100,00 %  100,00 %
ALT: cambio de mano                               69,39 %    71,43 %   67,35 %
Misma mano dos veces                              30,61 %    28,57 %   32,65 %
Mano izquierda, con pulgar                        49,00 %    56,00 %   42,00 %
Mano derecha, con pulgar                          51,00 %    44,00 %   58,00 %
SFB: mismo dedo, otra tecla, seguidas              8,16 %     8,16 %    8,16 %
SFS a 1: mismo dedo y tecla, con 1 en medio       10,42 %    10,42 %   10,42 %
SFS a 1: mismo dedo, otra tecla, con 1 en medio   12,50 %    12,50 %   12,50 %
Esfuerzo                                             5,55       5,55      5,55

Avisos
Los dos pulgares se reparten a medias las teclas que comparten (A03): si usas siempre el mismo, asígnasela.
Inicios de línea: no aplicable, no hay saltos de línea en el texto.
```

### Recorrido, LSB, tijeras y filas

Todo se mide desde la tecla de reposo de cada dedo, de centro a centro, en `u` (el lado de una tecla normal). Son estimaciones de la geometría, no movimientos observados.

- **LSB**: dos pulsaciones seguidas de dedos contiguos de una mano (sin pulgares) que se separan a lo ancho 1 u más que en reposo; `--lsb` cambia esa medida.
- **Tijeras**: lo mismo, pero a distinta altura: de una fila, o de dos o más, y cuántas con el medio o el anular abajo. Las cinco van en «Métricas», tras SFB.
- **Recorrido**: cada pulsación va del reposo a la tecla y vuelve; seguidas con un mismo dedo, va de una tecla a la otra. En u por carácter: total, sin pulgares y por dedo, y el alcance medio por pulsación.
- **Filas**: en qué fila, desde el reposo de su dedo, cae cada pulsación; los pulgares, aparte.
- **Parejas que más pesan**: las diez de LSB y de tijeras de dos filas. Si dos teclas se llaman igual, como los dos Shift, se añade su id: `Shift (B11)`.

Si un dedo que pulsa algo no tiene reposo, todo esto sale como `no disponible` y los avisos dicen qué dedo es. Se marca con `zka keyboard finger ARCHIVO TECLA DEDO --rest`.

Las teclas que comparten los pulgares se miden dos veces, con cada pulgar, y se da la media: por eso hay medias pulsaciones (`3,5`). Es una convención, no lo que haces tú: si usas siempre el mismo pulgar, asígnale la barra. Si con uno de los dos no se puede escribir todo, se usa solo el otro y se avisa.

El texto puede ser un corpus o un compuesto (`compose:NOMBRE`); las tablas externas todavía no. En un compuesto no hay recuentos, solo proporciones: donde iría la cantidad se ve `—`, y en lo que falta queda el porcentaje.

### Esfuerzo

El esfuerzo es **un modelo con pesos elegidos, no una medida**: solo se comparan cifras del mismo perfil. Cada pulsación cuesta el peso del dedo, que crece con lo que la tecla se aparta de su reposo, y a dos teclas distintas seguidas de un mismo dedo o de dos contiguos se les suma un castigo, mayor cuantas más filas las separan; los pulgares no cuentan como contiguos. Todas las cifras van por carácter escrito. Con la frase de arriba:

```text
Esfuerzo
Perfil: Equilibrado. Fórmula: línea recta.
Es un modelo con pesos elegidos, no una medida: solo se comparan cifras del mismo perfil.
Medida                     Por carácter
Total                              5,55
Teclas                             5,06
Parejas                            0,49
Parejas: mismo dedo                0,36
Parejas: meñique y anular          0,07
Parejas: anular y medio               0
Parejas: medio e índice               0
Parejas: LSB                       0,06
Meñique izquierdo (LP)             1,83
(y los otros nueve dedos)

Parejas que más pesan en el esfuerzo
Primera      Segunda  Por carácter
a        Shift (B99)          0,17
p        Shift (B11)          0,11
ñ        Shift (B11)          0,08

Según el perfil
Perfil          Total por carácter
Equilibrado                   5,55
Suave                         4,58
Fuerza                        8,21
Solo distancia                2,79
```

`--effort PERFIL` elige el perfil: el id de uno de fábrica, el nombre de uno tuyo o la ruta de un `.json`. Sin un reposo que haga falta, el esfuerzo sale como `no disponible`.

### Perfiles de esfuerzo

Hay cuatro de fábrica, que no se modifican:

| Id | Nombre | De dónde sale |
|---|---|---|
| `balanced` | Equilibrado (por defecto) | Factores y tabla del modelo de Colemak-DH, a juicio de su autor; el LSB y el pulgar, de ZKA |
| `light` | Suave | De ZKA; sigue el orden de velocidad medido |
| `strength` | Fuerza | Inverso del reparto de la fuerza de agarre medida (Li, 2002), que probablemente exagera el meñique |
| `distance` | Solo distancia | Sin juicio sobre dedos ni parejas |

Para cambiar algo se copia uno y se edita la copia:

```powershell
zka effort list
zka effort copy balanced "El mío"
zka effort set "El mío" LP 2
zka effort set "El mío" same_finger.two 5
zka effort set "El mío" target 8 10 12 15 5 5 15 12 10 8
zka effort show "El mío"
zka effort reset "El mío"
zka effort rename "El mío" Otro
zka effort delete Otro --yes
```

```text
Perfil          Se pide con      Origen      Fórmula
Equilibrado        balanced  de fábrica  línea recta
Suave                 light  de fábrica  línea recta
Fuerza             strength  de fábrica  línea recta
Solo distancia     distance  de fábrica  línea recta
```

Las claves de `set` son `formula` (`sum`, `straight` o `log`), los dedos (`LP` … `RP`), `up`, `down`, `side`, `same_finger`, `pinky_ring`, `ring_middle` y `middle_index` con `.same`, `.one` o `.two`, `lsb` y `target`. Los pesos van de 0 a 10. La fórmula `straight` mide la distancia en diagonal, con lo que pese cada dirección. `lsb` se suma a una pareja de dedos contiguos que estira hacia los lados desde el umbral que se elige en **Opciones** (en la consola, `--lsb`). `target` es la carga que se busca: diez porcentajes, de `LP` a `RP`, que suman 100, o `none`. No entra en el esfuerzo; con él, `analyze` dice además cuánto se aparta la carga de cada dedo (con el perfil de arriba y otra frase):

```text
Carga objetivo
Dedo                      Carga  Objetivo  Desviación
Meñique izquierdo (LP)  14,44 %    8,00 %    +6,44 pp
Anular izquierdo (LR)    6,67 %   10,00 %    −3,33 pp
(y los otros ocho dedos)
Total                                        28,89 pp
```

`reset` devuelve la fórmula y los pesos del de fábrica del que salió; el nombre y el objetivo se quedan.

Cada perfil tuyo es un archivo de `datos\perfiles`, junto al programa; la ventana y la consola leen los mismos. Para guardarlos aparte se copia esa carpeta; borrar `datos` los borra. La variable de entorno `ZKA_DATA` cambia la carpeta `datos`. Un archivo dañado se avisa y no impide usar los demás.

### Opciones

| Opción | Qué cambia |
|---|---|
| `--scope text` / `alphabetic` | Todo lo escrito (por defecto) o solo lo alfabético |
| `--thumbs include` / `exclude` | Si los pulgares cuentan en el ritmo de las manos |
| `--shift opposite` / `left` / `right` | El Shift preferido: el de la mano contraria (por defecto), el izquierdo o el derecho |
| `--numpad` | Las cifras se escriben con el teclado numérico, si el teclado lo tiene; los signos y Enter, no, salvo un signo que solo esté ahí. Sin la opción, el numérico no cuenta |
| `--caps-lock` | Escribe las rachas de mayúsculas con Bloq Mayús. El teclado necesita una tecla `Caps` con dedo |
| `--key CARÁCTER=TECLA` | Si un carácter está en varias teclas, usa esa. La tecla se nombra por su id o por lo que escribe, y debe escribir el carácter. Se puede repetir; el espacio es `U+0020` |
| `--effort PERFIL` | El perfil del esfuerzo (`balanced` por defecto) |
| `--lsb 0,25..3` | Separación en `u` desde la que hay LSB (1 por defecto), con punto o coma |
| `--decimals 0..8` | Decimales (2 por defecto) |
| `--report ARCHIVO.html` | Además, guarda un informe. `--overwrite` reemplaza el que haya |

Con la misma frase y `--caps-lock`, las pulsaciones pasan de 50 a 43, las de cada carácter de 1,39 a 1,19 y la parte del meñique derecho de 16,00 % a 4,65 %. A cambio, lo que mira tres pulsaciones seguidas sale como `no disponible` cuando hay rachas escritas así.

### Leer las cifras

- `0` es cero observado. `no disponible` es que falta algo para calcularlo (se dice qué), e `indefinido`, que no hay sobre qué calcularlo. Ninguno de los dos es cero.
- Un porcentaje menor que 100 nunca se escribe como 100: sale `>99,99 %`. Lo mayor que cero que no llega al último decimal sale `<0,01 %`.
- El orden en que se pulsan los modificadores, el dedo de cada tecla (el que diga el teclado, siempre el mismo salvo en las que comparten los pulgares) y el Shift elegido letra a letra son supuestos: al teclear de verdad cambian. Los dedos se cambian con `zka keyboard finger`.
- La comodidad y la velocidad no se miden.

### El informe

```powershell
zka keyboard analyze analisis.json frase --report analisis.html
```

```text
escrito analisis.html: análisis con las frecuencias de frase@1. Los grafemas y sus frecuencias pueden revelar partes de los textos.
```

Se abre con el navegador y no necesita internet: da primero de qué es y los avisos, después la cobertura con un dibujo del teclado y las cargas, y después lo demás. Lleva lo mismo que la consola, una frase por cada métrica, y los límites; en el dibujo, cada tecla lleva escrita su parte de las pulsaciones. No lleva los textos, pero léelo antes de compartirlo.

## Elegir teclado en la ventana

**+ Nuevo teclado**, el primer botón de la barra, tiene a la izquierda un buscador (por ejemplo «azerty», «aleman», «tkl» o «dvorak latam») y tres pestañas: forma, tamaño y distribución. A la derecha se ve el dibujo, lo elegido y lo que queda sin sitio. Lo que no combina sale apagado, con el motivo; si al cambiar de forma algo deja de caber, se dice qué se pone en su lugar. **Crear** abre el teclado y recuerda la elección; el teclado se llama como lo elegido, sin el 60 % ni la distribución si es la de su forma (`ISO`, `ISO · 100 % · Dvorak latinoamericano`). Con el ratón o con las flechas, Inicio, Fin, Enter y Esc.

El nombre del teclado, con **cambiar ▾**, abre el mismo diálogo con lo del teclado abierto ya marcado. **Cambiar** lo sustituye: lo que hayas cambiado en él no pasa al nuevo, y si hay cambios sin guardar se pregunta antes. Un teclado cuya forma no es de las de fábrica, como uno importado de KLE, no marca nada suyo. **Abrir** queda para archivos.

## Ver el teclado en la ventana

**Dedo** colorea cada tecla por su dedo. Las teclas de reposo llevan una raya bajo la letra, una por dedo, y un color más marcado que las demás. Cada dedo reposa en una sola tecla: al marcarlo en otra, deja la anterior, y la casilla marcada queda bloqueada. En **Dedo**, «Los dos pulgares (mitad y mitad)» reparte la tecla entre los dos, y cada uno marca su reposo por separado. Si cambiar el dedo de una tecla o dejar de compartirla deja sin reposo a un dedo que pulsa algo, se avisa sobre el teclado.

**Carga** colorea por pulsaciones. Con **Todo**, cada tecla lleva las suyas; con **Solo lo que se ve**, las que cuentan en la capa y el nivel a la vista, también en % de todas las pulsaciones. Lo que se mantiene (Shift, AltGr, la tecla de capa) cuenta donde la tecla que escribe; la tecla muerta, en su sitio; y con Bloq Mayús, las mayúsculas de una racha y las pulsaciones de Bloq Mayús, en Shift. La imagen y el SVG exportados llevan lo mismo que se ve.

**Esfuerzo** colorea cada tecla por lo que cuesta pulsarla con el perfil elegido, con dos decimales, de la que menos a la que más de ese teclado. No depende del texto ni de la capa: se ve sin proyecto. Una tecla sin dedo, o cuyo dedo no tiene reposo, va sin cifra y se dice. La imagen y el SVG exportados llevan lo que se ve.

El panel da «Esfuerzo» por carácter tras «Recorrido». El perfil se elige en **Opciones** → **Esfuerzo** y se recuerda en `datos\preferencias.json`. **Ver y editar perfiles…** abre «Perfil de esfuerzo»: a la izquierda los de fábrica y los tuyos; a la derecha, el elegido, con la fórmula, un ejemplo con una tecla del teclado abierto y cada valor con su explicación. Los de fábrica se copian para cambiarlos. Los tuyos se guardan, se restauran, se renombran y se borran; si se borra el que está en uso, se vuelve a «Equilibrado». La ventana vuelve a leer el perfil en uso al abrir **Opciones** o «Perfil de esfuerzo» y al volver a ella; si un archivo cambió desde que se abrió la ficha, **Guardar** pregunta antes de pisarlo. **Restaurar** deja la carga objetivo que se ve.

En cursiva va la mayúscula que sale sola de su letra y el rótulo que no escribe nada.

**Apariencia** → **Letra** elige entre Noto Sans, que va dentro del programa, y Segoe UI, la de Windows. Se recuerda en `datos\preferencias.json`, y **Olvidar lo último usado** no la borra. La imagen y el SVG exportados usan la letra `sans-serif` de quien los abre.

Con un proyecto abierto, el panel compara cada cifra con la que había al abrir: `–` es sin cambio, y `n/d`, que no se puede comparar. **Opciones** abre una ventana con lo que cambia el cálculo, cada cosa con su explicación y su valor de fábrica; son las mismas opciones de la consola, y el botón dice cuántas has cambiado. **Ver todas** enseña todo lo de la consola, con un índice y las métricas primero.

## Si la ventana se interrumpe al importar

Si el proceso muere mientras guarda, junto al proyecto puede quedar `proyecto.zka-journal`. **No lo borres: dañarías el proyecto.** La ventana lo dice al abrirlo y ofrece «Recuperar», que deshace lo que quedó incompleto.

También puede quedar una carpeta `.zka-tmp-…` junto al proyecto. No pisa nada y se puede borrar. En una carpeta comprimida, la comprobación de que cabe lo que se va a escribir puede quedarse corta: el proyecto sigue íntegro.

## Ayuda

`zka --help` lista todas las órdenes y opciones, y `zka stats` (o `corpus`, `compose`…) las de un grupo. Con `--lang en`, en inglés.

## Construirlo tú mismo (opcional)

Con [Rust](https://rustup.rs) y las Build Tools de C++ de Visual Studio (la carga «Desarrollo para el escritorio con C++»), en la carpeta del código: `cargo build --release --bin zka`. Queda en `target\release\zka.exe`; cópialo a otra carpeta, porque `target` se borra al limpiar.
