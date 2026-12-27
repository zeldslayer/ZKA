# Encargo U3 (rama `u3`)

Dos partes, en orden, con un commit por comportamiento. Las pruebas existentes de U1 y U2 no se modifican; se añaden otras.

## Parte A — correcciones autorizadas por Q59

Ningún conteo cambia. Números según `docs/REVISION-U1-U2.md`.

1. `extract` da siempre `TooLarge` cuando el texto no cabe, nunca `GraphemeTooLong`. Con `max_text_bytes: 2`, `a` + 8, 9 y 30 veces U+0301 → `TooLarge { max_text_bytes: 2 }`. Una fuente interminable de U+0301 también termina, con ese error.
2. La CLI experimental usa `import::manual`: argumento U+FEFF + `a` → código 0, salida con una fila (`n1 1 1 a`) y aviso en stderr. Sin marca, stderr sigue vacío.
3. Documentar en `analyze` y en `docs/U2.md` que `ErrorKind::Interrupted` se reintenta y no cancela.
4. Pruebas del límite exacto con `analyze`: `max_grapheme_bytes: 9` acepta U+1100 ×3 (9 bytes) y rechaza ×4. `max_grapheme_bytes: 2` acepta `ι`+U+0308+U+0301 (U+0390, 2 bytes en NFC).
5. Ampliar la reparación aleatoria a UTF-16 LE, longitudes impares y Windows-1252. Regla (Q55.5): un U+FFFD por fragmento; en UTF-16, un byte suelto final es un fragmento, y si lo precede un sustituto alto sin pareja, ambos forman uno solo. En 1252 solo son inválidos 81, 8D, 8F, 90 y 9D.
6. `AnalysisError`: `Display` «documento n.º {posición + 1}: {causa}» y `Error` con `source`. `timeout-minutes: 20` en Actions. `Replaced::count` e `Invisible` con `checked_add` → `CountOverflow`. Comentarios: `EncodingChoice::Explicit` sí comprueba la marca; `lib.rs` describe también U2 y U3. `medir.rs` acepta rutas no Unicode.
7. Invisibles: añadir U+2800 y U+13430..=U+1343F.

## Parte B — U3: identidad y perfil estadístico

### B0. Separar `import.rs` (hallazgo 10)

Mover sin cambios a `src/import/`: `mod.rs` (interfaz pública), `decode.rs` (marcas, decodificadores, lectura), `stream.rs` (tubería y grafemas). Las rutas públicas no cambian. Commit propio, solo movimiento.

### B1. `zka_core::identity`

```rust
pub const SCHEME: &str = "KLS-FP/1";
pub struct Fingerprint(/* privado: [u8; 32] */);   // Copy, Eq, Ord, Hash; Display y Debug en hex minúscula
impl Fingerprint {
    pub fn of_segments<S: AsRef<str>>(segments: &[S]) -> Self; // normaliza cada segmento (LF, NFC); no retira U+FEFF
    pub fn as_bytes(&self) -> &[u8; 32];
    pub fn partition(&self, partitions: NonZeroU64) -> u64;    // primeros 8 bytes u64 BE % K
}
```

Serialización: `KLS-FP` ASCII, versión u16 BE = 1, número de segmentos u64 BE y, por segmento, longitud en bytes UTF-8 u64 BE y contenido en normalización base. SHA-256 de todo. Dependencia: `sha2` fijada con `=`; el `Cargo.lock` se confirma.

| Segmentos (JSON) | SHA-256 | K=256 | K=10 |
|---|---|---|---|
| `[]` | `906846099a6a972e1f6ac66ff75bbdf98556e9caebba398cf9d34ff6a82e1879` | 46 | 4 |
| `[""]` | `0f4a589d189e22d62c36c0c81de95a848424e731888455072d664c8845945e20` | 214 | 4 |
| `["", ""]` | `06e157d47381aec6e87c298be2b1557840a17a2c060b872f7356ba9132d9c2fb` | 198 | 6 |
| `["\u00e9"]` | `faa6dcc78446e5e59741bc9475bfa3b4e9d32335e3b957ad7e8e48aeafccc9df` | 229 | 5 |
| `["ab", "c"]` | `64ec11e9327925342fe0b777262babfbc8b70f667de18a9b494b7c5a2ec4b063` | 52 | 6 |
| `["a", "bc"]` | `503cc3edd8e0779e4da8ba66061997de474efb2b2efb99fd098326ebec6a15e4` | 158 | 4 |
| `["abc"]` | `f066f6eb24c20b58f5efaab79df6ace26ae5caaedc88811c62e3345bc28f9917` | 88 | 2 |
| `["c", "ab"]` | `967fe35fe491577b7d18ed9f45d77a9304c89f3178616c9b3b5a881e3791cfd5` | 123 | 7 |
| `["a\nb"]` | `81c4c1d3f323855ca95fa024f28289d6cb3567352dc05b84775fbc5c3877ff85` | 92 | 2 |
| `["\ufeffa"]` | `b041f5c65414dd8d3e10c06b681e5c67a8836896d027ffaae76b30181cc56822` | 141 | 5 |
| `["\u0000"]` | `9ed588c272a1ad29305db5b0af91897a0d79fd607c7cf85191cb8c0320455084` | 41 | 5 |
| `["banana"]` | `f11eb5ae2d92e71627cd980252b15c2011cfe40b25e98634a306b5c40fda7bdb` | 22 | 0 |
| `["ab"]` | `7197fda40f3fa49ef2eeec2f214ba569c5dc1004bd6eb851f716cc0e487e13ca` | 158 | 6 |
| `["cd"]` | `da95e7aa3554b7d0057c0f049462556ae7b4ea33c28b091093033e2498579b79` | 208 | 6 |
| `["\ud83d\udc69\u200d\ud83d\udc69\u200d\ud83d\udc67"]` | `d20153b103ec48dc156c07a476b4ee0f78c07a1f90bf00e238ba6507cc07cc50` | 220 | 2 |
| `["x*200000"]` | `3d608856d3bdce887a16736bec8124512abe6da2a23b54f24a8a98ebff86f891` | 136 | 6 |

`["e\u0301"]` = `["é"]`; `["a\r\nb"]` = `["a\rb"]` = `["a\nb"]`. K=1 da siempre 0.

### B2. Transformaciones registradas (hallazgo 8, D-085)

`Extraction`, `ManualText` y `DocumentReport` ganan `line_endings_changed: bool` (había algún CR) y `composition_changed: bool` (NFC alteró el texto, después de pasar a LF). El cálculo es incremental, con memoria acotada por el búfer de NFC: comparar en paralelo lo que entra y lo que sale de NFC.

| Texto | saltos | composición |
|---|---|---|
| `aé\n` | no | no |
| `a\r\n` / `a\r` | sí | no |
| `e`+U+0301 | no | sí |
| U+212B | no | sí |
| `a`+U+0301+U+0323 | no | sí (reordena) |
| `x`+U+0323+U+0301 | no | no |
| U+1100 U+1161 `\r` | sí | sí |

En `manual` se combinan todos los segmentos.

### B3. `zka_core::profile`: perfil estadístico de un corpus

Un `CorpusProfile` es inmutable: sin métodos que lo modifiquen ni campos públicos (Q13).

```rust
pub struct Configuration { pub processing: corpus::Profile, pub families: Vec<Family> } // familias ordenadas y sin repetir al construir
pub struct Source<F> { pub open: F, pub options: Options }   // F: FnMut() -> io::Result<R>, R: Read
impl CorpusProfile {
    pub fn build<F, R>(configuration: Configuration, sources: impl IntoIterator<Item = Source<F>>, limits: &Limits) -> Result<Self, AnalysisError>;
    pub fn extended<F, R>(&self, sources: ..., limits: &Limits) -> Result<Self, AnalysisError>; // perfil nuevo; self intacto (Q16)
    pub fn configuration(&self) -> &Configuration;
    pub fn counts(&self) -> &Counts;
    pub fn documents(&self) -> u64;           // con multiplicidad
    pub fn unique_documents(&self) -> u64;
    pub fn manifest(&self) -> &BTreeMap<Fingerprint, u64>; // huella -> multiplicidad (Q19)
    pub fn observations(&self) -> &Observations;
    pub fn compare_documents(&self, reference: &Self) -> DocumentComparison; // Q15
}
pub struct Observations { // sumas por documento; sin rutas ni nombres
    pub encodings: BTreeMap<Encoding, u64>, pub byte_order_marks: u64, pub line_endings_changed: u64,
    pub composition_changed: u64, pub repaired_documents: u64, pub replacements: u64, pub invisible: Invisible,
}
pub enum DocumentComparison { Same, Different { missing: u64, added: u64 } } // ocurrencias que faltan o sobran respecto a la referencia
```

- `Encoding` necesita `Ord`: es aditivo.
- La serialización exige la longitud antes del contenido: cada fuente se abre dos veces. La primera pasada mide el texto base; la segunda calcula huella y conteos a la vez. El texto nunca se retiene. Si la longitud difiere entre pasadas: `ImportError::SourceChanged`. Un fallo de `open` es `ImportError::Read`.
- (Corregido tras la revisión: con varios motivos de fallo manda la primera lectura.) Los límites, errores y atomicidad son los de `analyze` (Q17): un fallo impide el conjunto e identifica el documento. En `extended`, la posición se cuenta dentro de lo añadido y `max_entries` se aplica al total.
- La huella depende solo del texto base: es idéntica con cualquier `Configuration`.
- Todo contador usa `checked_add` → `CountOverflow`. Un corpus sin documentos es válido: N=0.
- Los conteos son iguales a los de `analyze` con las mismas fuentes. Comparte su código; no dupliques la tubería.

Valores esperados (familias n1 y n2, procesamiento por defecto):

| Caso | Resultado |
|---|---|
| `banana`, `ab`, `ab` | documentos 3, únicos 2; N=10; bigramas T=7: an 2, ba 1, na 2, ab 2; manifiesto: huella de `["banana"]` 1 y de `["ab"]` 2 |
| construir `banana` y extender con `ab`, `ab` | igual (`==`) al anterior; el original conserva N=6 |
| orden `ab`, `banana`, `ab` | igual (`==`) al anterior |
| `ab`,`ab` frente a referencia `ab` | Different { missing: 0, added: 1 } |
| `ab`,`cd` frente a referencia `ab`,`banana`,`banana` | Different { missing: 2, added: 1 } |
| `é` en UTF-8, con marca, UTF-16 LE con marca y como `e`+U+0301 | documentos 4, únicos 1; codificaciones UTF-8 3 y UTF-16 LE 1; marcas 2; composición 1 |
| `a,b` con coma Preserve / Remove / Boundary | misma huella las tres; bigramas `a,` `,b` / `ab` / ninguno |
| U+FEFF U+FEFF `a` leído de archivo | huella de `["\ufeffa"]` |
| archivo de 200 000 `x`, lecturas de 1 a 5 bytes | huella de la tabla |
| fuente que en la segunda apertura da `abc` en vez de `ab` | documento 0, `SourceChanged` |
| segundo documento inválido | error con documento 1, sin perfil |

### B4. Documentación

`docs/U3.md` con contrato y límites, en el formato de `docs/U2.md`, sin tabla de evidencia (la añade quien encarga). No toques `docs/APROBACIONES.md` ni `docs/norma/`.
