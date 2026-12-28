# Uso de `zka`

Guía para importar textos, ver su estadística, compararlos y mezclarlos.

**Antes de empezar.** No hay ningún ejecutable para descargar: hay que construirlo en tu equipo a partir del código. Necesitas [Rust](https://rustup.rs) y, en Windows, también las **Build Tools de C++** de Visual Studio (la carga «Desarrollo para el escritorio con C++»). Las órdenes de esta guía y las salidas que muestra se probaron en Linux; en Windows no las he ejecutado.

Cuatro palabras: un **grafema** es lo que ves como un carácter (`á` es uno, el espacio es otro); un **patrón** es el grafema o la combinación que se cuenta; una **ventana** es cada posición del texto donde cabe un patrón; y **«por 100 grafemas»** es cuántas veces aparece por cada cien grafemas de texto.

## Preparar (Windows, PowerShell)

En la carpeta del código:

```powershell
cargo build --release --bin zka
Set-Alias zka "$PWD\target\release\zka.exe"
$env:ZKA_PROJECT = "$([Environment]::GetFolderPath('MyDocuments'))\teclado.zka"
```

La última línea dice dónde se guarda tu trabajo (el «proyecto»): en tu carpeta de Documentos, que quizá esté dentro de OneDrive; si no quieres que se sincronice, escribe otra ruta. Las dos últimas líneas valen solo para esa ventana: repítelas al abrir otra. Sin la última, el proyecto se guarda junto a `zka.exe`, dentro de `target`, y se perdería al limpiar la construcción.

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

- `diario` y `notas` son los nombres que eliges para cada **corpus** (conjunto de textos). Un nombre no puede acabar en `@` y cifras ni empezar por `compose:` o `corpus:`.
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

`profile show` dice de qué está hecho el corpus. `stats show` da las frecuencias: `n1` letras sueltas (lo que sale si no dices nada), `n2` parejas, `n3` tríos, `s1` pares separados por un carácter. `␠` es el espacio. Sin `--limit` salen 20 filas; `--limit 0`, todas. Con `--plain` (columnas separadas por tabuladores, para otro programa) salen todas.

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

## Ayuda

`zka --help` lista todas las órdenes y opciones, y `zka stats` (o `corpus`, `compose`…) las de un grupo. Con `--lang en`, en inglés.
