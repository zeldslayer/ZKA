# Uso de `zka`

Guía para importar textos, ver su estadística, compararlos y mezclarlos.

**Antes de empezar.** No hay ningún ejecutable para descargar: hay que construirlo en tu equipo a partir del código, con [Rust](https://rustup.rs) instalado. Las órdenes de esta guía se probaron en Linux; en Windows no las he ejecutado. Solo cambian las barras de las rutas y la forma de preparar la ventana.

## Preparar (Windows, PowerShell)

En la carpeta del código:

```powershell
cargo build --release --bin zka
Set-Alias zka "$PWD\target\release\zka.exe"
$env:ZKA_PROJECT = "$HOME\Documents\teclado.zka"
```

La última línea dice dónde se guarda tu trabajo (el «proyecto»). Las dos últimas valen solo para esa ventana: repítelas al abrir otra. Sin la última, el proyecto se guarda junto a `zka.exe`, dentro de `target`, y se perdería al limpiar la construcción.

Después, ve a la carpeta donde estén tus textos (`cd "ruta"`). En los ejemplos hay una carpeta `mis textos` con una carpeta `diario` (dos archivos `.txt`) y un archivo `notas.txt` con una nota por línea.

## Importar

```powershell
zka corpus import diario "mis textos\diario"
zka corpus import notas "mis textos\notas.txt" --lines
zka corpus list
```

- `diario` y `notas` son los nombres que eliges para cada **corpus** (conjunto de textos).
- Una carpeta equivale a sus archivos `.txt`; cada archivo es un documento. Con `--lines`, cada línea es un documento.
- Los textos deben estar en UTF-8 (lo normal en el Bloc de notas). Si uno antiguo da «secuencia no válida», prueba `--encoding windows-1252`.
- Para añadir textos después: `zka corpus add diario "mis textos\notas.txt" --lines`. No borra la versión anterior: crea la 2.

## Ver

```powershell
zka profile show diario
zka stats show diario --limit 5 --decimals 2
zka stats show diario --family n2 --limit 5 --decimals 2
zka stats show diario --pattern "á"
```

`profile show` dice de qué está hecho el corpus. `stats show` da las frecuencias: `n1` letras sueltas (lo que sale si no dices nada), `n2` parejas, `n3` tríos, `s1` pares separados por un carácter. `␠` es el espacio. Sin `--limit` salen 20 filas; `--limit 0`, todas.

Ejemplo de resultado:

```
diario@1 · n1 · ventanas 78 · patrones distintos 24 · mostrados 5 de 24
patrón  conteo      %  por 100 grafemas
␠           14  17,95             17,95
a           12  15,38             15,38
```

Los avisos («muestra pequeña», por ejemplo) no impiden nada: advierten de que con tan poco texto las cifras dicen poco.

## Comparar

```powershell
zka stats compare diario notas --limit 5 --decimals 2
```

La última columna es el porcentaje del segundo (`notas`) menos el del primero (`diario`), en puntos. Salen primero las mayores diferencias.

## Mezclar

```powershell
zka compose mix mezcla diario=70 notas=30
zka stats show compose:mezcla --limit 5 --decimals 2
zka compose list
```

La mezcla da a `diario` un peso de 70 y a `notas` de 30, sea cual sea el tamaño de cada uno. No tiene conteos (salen como `—`). Se escribe `compose:mezcla` para distinguirla de un corpus. Un peso con decimales va entre comillas: `"notas=0,5"`.

## Guardar una copia y borrar

```powershell
zka project verify
zka project backup copia.zka
zka corpus delete notas@1
```

La última orden **no borra**: explica qué borraría. Se borra añadiendo `--yes`. Una versión que use una mezcla no se puede borrar mientras exista la mezcla (`zka compose delete mezcla@1 --yes`).

## Ayuda

`zka --help` lista todas las órdenes y opciones. Con `--lang en`, en inglés.
