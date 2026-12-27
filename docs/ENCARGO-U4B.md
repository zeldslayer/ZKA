# Encargo U4-B: escala y almacén de perfiles

Rama `u4`, después de U4-A. Un commit por comportamiento. Las pruebas existentes no se modifican.

Base: D-052, D-054, D-051, Q13 (versiones inmutables), Q18 (borrado), Q19 (huellas conservadas por defecto), Q21 (respaldo), ADR 0017 y 0018.

## B0. Antes del almacén: escala real

Con 1 M de líneas (125 M de grafemas) el modo por líneas tarda 164 s. Un prototipo desechable bajó a 62 s cambiando solo la función hash; contar directamente en la partición no ayudó, así que no se hace.

1. Tabla de patrones (`HashMap<Key, u64>`) con un hash propio, privado y seguro: por cada `u32`, `estado = plegar((estado ^ palabra) × 0x9E3779B97F4A7C15)`, con `plegar` = mitad baja XOR mitad alta del producto de 128 bits. Estado inicial: semilla aleatoria por proceso obtenida de `RandomState`, para que un texto no pueda preparar colisiones. El diccionario de grafemas conserva SipHash, porque sus claves salen directas del texto.
2. El conteo del documento siguiente reserva la capacidad que usó el anterior, para no redimensionar en cada línea, sin retener más de lo que ocupó ese documento.
3. Sin familias solicitadas no se numera ningún grafema. Con familias, tener más grafemas distintos que `max_entries` también es `TooManyEntries` (memoria acotada aunque no se forme ninguna ventana). Prueba: familias [Skipgrams(1)], regla Boundary para `|`, texto `a|b|c`, máximo 2 → `TooManyEntries`; máximo 3 → 5 grafemas contados menos las fronteras, es decir N=3 y T=0.
4. Aceptación: los conteos no cambian; medido con `medir.rs` antes y después; el orden de iteración de una tabla nunca llega a un resultado.

`docs/U4.md` registra que, al hacerse en una pasada, un archivo con varios fallos puede dar otro de ellos (`TooManyEntries` en lugar de `Invalid`).

## Interfaz: `zka_core::store`

```rust
pub struct Store;                       // una conexión SQLite
impl Store {
    pub fn create(path: &Path) -> Result<Self, StoreError>;   // AlreadyExists si el archivo existe
    pub fn open(path: &Path) -> Result<Self, StoreError>;     // NotFound si no existe; nunca lo crea
    pub fn publish(&mut self, corpus: &str, profile: &CorpusProfile) -> Result<u32, StoreError>; // versión nueva
    pub fn list(&self) -> Result<Vec<Entry>, StoreError>;     // por nombre y versión
    pub fn load(&self, corpus: &str, version: u32) -> Result<CorpusProfile, StoreError>;
    pub fn rename(&mut self, corpus: &str, name: &str) -> Result<(), StoreError>;
    pub fn delete(&mut self, corpus: &str, version: u32) -> Result<(), StoreError>;
    pub fn verify(&self) -> Result<(), StoreError>;           // integridad de SQLite y carga completa de cada perfil
    pub fn back_up(&self, destination: &Path) -> Result<(), StoreError>;
}
pub struct Entry { pub corpus: String, pub version: u32, pub documents: u64, pub graphemes: u64, pub partitions: u32 }
#[non_exhaustive] pub enum StoreError { AlreadyExists, NotFound, NotAStore, Incompatible { .. }, UnknownProfile, NameTaken, InvalidName, Corrupt { .. }, Busy, Storage(..) } // Display en español y Error con source
```

## Comportamiento

- `load` devuelve un perfil igual (`==`) al publicado: configuración, conteos, parciales por partición, K, manifiesto, observaciones y orígenes. Se puede ampliar con `ProfileBuilder::extending`.
- Las versiones empiezan en 1, crecen de una en una y no se reutilizan aunque se borre la última o todas. No hay forma de modificar una versión publicada. `rename` cambia la etiqueta de todas sus versiones; si el nombre existe, `NameTaken`, también si es de un corpus sin versiones.
- Nombre de corpus: de 1 a 200 caracteres, sin controles ni espacios en los extremos; se compara en NFC y distingue mayúsculas.
- Toda escritura es una transacción: si falla o se interrumpe, el almacén queda como antes.
- Familia contada y vacía se distingue de familia no contada. Una partición sin documentos no ocupa filas. `u64` completo, sin pasar por enteros con signo ni coma flotante: BLOB de 8 bytes big-endian.
- `delete` elimina filas, bloques, diccionario y huellas de esa versión. `secure_delete` activado; la documentación no promete borrado irrecuperable.
- `back_up`: copia coherente con la API de respaldo de SQLite a un archivo temporal junto al destino, comprobada con `verify` y renombrada al terminar. Si el destino existe, `AlreadyExists` y no se toca. Si falla, no queda ni temporal ni destino.
- El archivo puede ser ajeno, estar truncado o manipulado: siempre error (`NotAStore`, `Incompatible` o `Corrupt`), nunca pánico, bucle ni reserva de memoria a partir de una longitud sin comprobar.

## Formato

- `rusqlite =0.44.0` sin funciones por defecto, con `bundled` y `backup`. Fijada con `=`; el núcleo de cálculo no depende de ella.
- `application_id` = 0x5A4B4131; `user_version` = 1. Diario DELETE, `synchronous=FULL`, `foreign_keys=ON`, `trusted_schema=OFF`, espera de 5 s si está ocupado. Tablas STRICT.
- Cada versión registra: `KLS-FP/1`, versión de Unicode, versión del códec (1), versión del programa y K. Si esquema, Unicode o códec no son los que admite este programa: `Incompatible`, sin reinterpretar.
- Cada versión guarda el SHA-256 de todo su contenido en un orden canónico definido y documentado; `load` lo recalcula. Dos perfiles iguales producen el mismo, sin importar el orden de los documentos.
- Diccionario por versión: grafemas en orden de bytes UTF-8, identificadores 0, 1, 2…
- Bloque por partición y familia: total de ventanas y entradas ordenadas por la tupla de identificadores. Cada entrada: primer identificador como diferencia con el de la entrada anterior (la primera, con 0), los demás directos y el conteo. Todo en LEB128 sin signo de longitud mínima.
- El decodificador rechaza: identificadores fuera del diccionario, orden no creciente o repetido, conteo 0, LEB128 no mínimo o mayor de 64 bits, bytes sobrantes, y total distinto de la suma de conteos.

| Bloque | Hex |
|---|---|
| `banana` n1 (a=0, b=1, n=2) | `000301010102` |
| `banana` n2 | `000202010001010002` |
| `banana` n3 | `000200020100020101000201` |
| n1 con (300: 18446744073709551615) y (4294967295: 128) | `ac02ffffffffffffffffff01d3fdffff0f8001` |
| vacío | (cero bytes) |

## Pruebas mínimas

- Ida y vuelta: corpus vacío, un documento vacío, `banana`+`ab`+`ab`+`cd`, familias contadas vacías, K = 1, 256 y 65 536, reglas de los tres tipos, líneas y texto manual, invisibles, reparaciones.
- Publicar, ampliar lo cargado y publicar: versiones 1 y 2, ambas intactas.
- Manipular cada tabla (cambiar un conteo, quitar una fila, alterar una huella, cruzar bloques entre particiones): `Corrupt`.
- Truncar el archivo en varios puntos, archivo de texto, SQLite ajeno, `user_version` 2: el error correspondiente.
- Dos conexiones: una con escritura abierta → la otra `Busy` (con espera corta configurable solo dentro del crate).
- Transacción abandonada antes de confirmar: el almacén no cambia.
- Rutas con espacios y tildes.

`examples/medir.rs` gana `--guardar ARCHIVO`: publica y vuelve a cargar, con tiempos y tamaño en disco, y `--particiones K`. Amplía `docs/U4.md` con el almacén, el formato canónico del resumen y los límites.
