# Encargo U4-A: memoria, particiones y formas de entrada

Rama `u4`. Un commit por comportamiento. Las pruebas existentes no se modifican. Los conteos públicos son idénticos antes y después: cualquier diferencia es un fallo.

## A1. Límite de marcas (Q62)

NFC retiene todo carácter cuya descomposición canónica empieza por clase combinante distinta de 0. U+0F73, U+0F75, U+0F81 y U+0344 tienen descomposición formada solo por marcas; U+0F73 tiene clase 0 y burla el límite. `bounded_marks` cuenta como marca todo carácter cuya descomposición canónica completa empiece por una marca.
- `extract` con `max_text_bytes: 2` sobre U+0F73 interminable → `TooLarge { max_text_bytes: 2 }`. `analyze` con `max_grapheme_bytes: 9` sobre lo mismo → `GraphemeTooLong { max_grapheme_bytes: 9 }`.
- Ningún texto que antes se aceptaba dentro de los límites se rechaza: `a` + U+0F73 con límite de grafema 7 se acepta.

## A2. Conteo con identificadores (D-064, Q64)

- Diccionario reversible grafema ↔ `u32`; patrones como tuplas de identificadores. Más de `u32::MAX` grafemas distintos es error, no truncamiento. Interno del crate: `Counts` y sus tipos públicos no cambian y se materializan al terminar.
- Segunda pasada de normalización y segmentación: solo hace falta si el perfil de procesamiento tiene alguna regla `Remove`. Sin ellas es la identidad (las fronteras son definitivas). Demuéstralo con una prueba que compare con `corpus::process` en textos difíciles con reglas `Boundary`.
- Objetivo medido con `examples/medir.rs`, seis familias, un archivo: al menos 3 veces la velocidad de partida. Mide antes de tocar, busca el cuello de botella con datos y anota ambas cifras. Sin `unsafe`, sin hilos.
- `max_entries` significa: patrones guardados (sumando familias y particiones) + patrones del documento en curso + grafemas de su ventana. Con un solo documento es lo mismo que hoy.

## A3. Particiones (D-095, D-104, Q22)

```rust
pub struct PartitionCount(/* privado */);            // 1..=65_536; Default = 256; Copy, Eq, Debug
impl PartitionCount { pub fn new(count: u32) -> Option<Self>; pub fn get(self) -> u32; }
impl CorpusProfile {
    pub fn partition_count(&self) -> PartitionCount;
    pub fn partition(&self, index: u32) -> Option<PartitionSummary>; // None si index >= K; vacía es Some con ceros
    pub fn partition_counts(&self, index: u32) -> Option<Counts>;
    pub fn folds(&self, folds: u32) -> Option<Vec<Fold>>;            // None si F no está en 1..=K; f = k mod F
    pub fn occupied_partitions(&self) -> u32;                         // M: con grafemas procesados > 0
    pub fn concentration(&self) -> Option<f64>;                       // K_balance; None si N = 0
    pub fn uncertainty(&self) -> Uncertainty;                         // Unavailable M<2, Exploratory 2..=5, Available >=6
}
pub struct PartitionSummary { pub documents: u64, pub unique_documents: u64, pub graphemes: u64, pub windows: BTreeMap<Family, u64> }
pub struct Fold { pub partitions: u32, pub summary: PartitionSummary, pub counts: Counts } // partitions: cuántos índices k agrupa
pub fn supports_cross_validation(folds: &[Fold]) -> bool; // al menos dos con grafemas
```

- La partición de un documento es `Fingerprint::partition(K)`. `build` y `extended` siguen igual y usan K=256; `extended` conserva el K del original.
- `counts()` es la suma entera exacta de los parciales, para todas las familias y denominadores. Las sumas usan `checked_add`.
- Memoria: representación dispersa con un diccionario por perfil. Ninguna estructura reservada para las particiones vacías más allá de una entrada mínima.
- `concentration` = (ΣN_k)²/ΣN_k² calculado con enteros de 128 bits y una sola división final; si no caben, `None`.

| Caso (K=256) | Esperado |
|---|---|
| `banana`, `ab`, `ab`, `cd` | k=22: 1 documento, N=6; k=158: 2 documentos, 1 único, N=4; k=208: 1 documento, N=2; resto vacías; M=3; Exploratory |
| lo mismo, F=10 | pliegue 2: `banana`; pliegue 8: `ab`,`ab`,`cd` con bigramas ab 2 y cd 1, T=3; los demás vacíos; pliegues 0–5 agrupan 26 índices y 6–9 agrupan 25; admite validación cruzada |
| lo mismo, F=1 | un pliegue igual al agregado; no admite validación cruzada |
| F=0 y F=257 | `None` |
| cinco documentos `ab` | M=1, Unavailable, documentos 5, únicos 1 |
| un documento vacío | M=0; k=214 tiene 1 documento y N=0 |
| diez particiones iguales / una con 2100 y nueve con 100 | concentration 10 / 2 (probar la fórmula con una función interna) |
| `é` con coma Preserve/Remove; CRLF/LF; é compuesta/descompuesta | misma partición (T-105.1 a T-105.3) |

## A4. `ProfileBuilder`: archivos, líneas y texto manual (Q63, F01)

```rust
impl ProfileBuilder {
    pub fn new(configuration: Configuration, partitions: PartitionCount, limits: Limits) -> Self;
    pub fn extending(profile: &CorpusProfile, limits: Limits) -> Self;
    pub fn add_file<F, R>(self, source: Source<F>) -> Result<Self, AnalysisError>;
    pub fn add_lines(self, source: impl Read, options: Options) -> Result<Self, AnalysisError>; // una línea, un documento
    pub fn add_text(self, segments: &[&str]) -> Result<Self, AnalysisError>;   // un documento manual, reglas de import::manual
    pub fn finish(self) -> CorpusProfile;
}
impl CorpusProfile { pub fn origins(&self) -> &Origins; }
pub struct Origins { pub files: u64, pub lines: u64, pub texts: u64, pub empty_lines: u64 }
```

- Los métodos consumen el constructor: tras un error no queda nada parcial (Q17). `build` y `extended` pasan a ser envoltorios.
- `AnalysisError::document`: documentos añadidos antes por ese constructor, con las líneas contadas una a una.
- **Líneas:** la fuente se lee una vez. Terminan en LF, CRLF o CR; el terminador no pertenece al documento. Un terminador final no crea otra línea. Las líneas de cero caracteres no crean documento y se suman a `empty_lines`; una línea con solo un espacio sí es documento. Ningún otro carácter (U+2028, U+0085, VT, FF) separa líneas. La marca inicial del archivo se retira una vez y se cuenta en la primera línea que sea documento; un U+FEFF al inicio de otra línea es contenido.
- `max_text_bytes` y los demás límites se aplican a cada línea. La memoria está acotada por una línea, no por el archivo. Las posiciones de los errores son las del archivo.
- Cada línea es el mismo documento que un archivo con ese contenido: misma huella y mismos conteos. `line_endings_changed` es falso para ellas.
- **Texto manual:** huella de todos sus segmentos; ninguna ventana los cruza. Codificación observada: UTF-8. Una lista vacía es `NoSegments`.

| Entrada | Esperado |
|---|---|
| líneas `ab\r\ncd\n\nab` | documentos 3, únicos 2, `empty_lines` 1; igual en `counts()`, `manifest()` y particiones a los archivos `ab`,`cd`,`ab` |
| `ab\n` / `ab` / `\n\n` / `` (vacío) | 1 / 1 / 0 (2 vacías) / 0 documentos |
| `a\rb` , `a\n\rb` | 2 documentos; 2 documentos y 1 vacía |
| UTF-16 LE con marca, `é\ne`+U+0301 | documentos 2, únicos 1; marcas 1 |
| `ab\nc\xFFd` | documento 1, `Invalid { encoding: Utf8, offset: 4 }` |
| `ab\n` + línea interminable de `x`, límite 1000 | documento 1, `TooLarge { max_text_bytes: 1000 }` |
| texto manual `["uno","dos"]` | huella `bb1b1e8f2528493fbaa874842bcc9a1c8e62d7bf03096a066ba5f3a1bd3b7aea`; sin bigrama `od` |

`["e", U+0301]` manual tiene dos segmentos y la huella de dos segmentos, distinta de la de `é`.

`examples/medir.rs` gana `--lineas`. Documenta el contrato en `docs/U4.md` (formato de `docs/U3.md`, sin tabla de evidencia).
