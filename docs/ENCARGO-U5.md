# Encargo U5: composición de corpus

Rama `u5`. Un commit por comportamiento. Base: D-067, D-073, D-084, D-086, METRICS §2, Q13, Q18, Q19, Q24–Q29, Q66, TP-025.

Autorizado a cambiar código aceptado solo donde lo dice este encargo. Las pruebas existentes no se modifican, salvo `manifest()` → `manifest().unwrap()` (Q66) y las que fijan `user_version` 1.

## A. Perfiles sin huellas (Q66)

- `CorpusProfile::without_fingerprints(&self) -> CorpusProfile`: igual, sin el manifiesto. Un corpus sin documentos queda como estaba: no hay nada que retirar.
- `manifest()` pasa a `Option<&BTreeMap<Fingerprint, u64>>`; `None` si se retiraron. Conteos, particiones, documentos y documentos distintos no cambian: se conservan los que se conocían.
- `DocumentComparison::Unverifiable` si a alguno de los dos le faltan huellas.
- Añadir documentos a un perfil sin huellas falla: `ImportError::NoFingerprints`, documento 0. `extending(..).finish()` sin añadir nada devuelve el mismo perfil.
- El almacén lo guarda y lo carga igual (`==`). Sin huellas se valida lo que queda: en cada partición, distintos entre 1 y documentos; suma de documentos igual al total. Documentos sin manifiesto significa «retirado».
- Documentar: una versión ya publicada conserva sus huellas hasta que se borre; con pocos documentos por partición, los conteos de una partición siguen siendo los de un documento.

## B. `zka_core::composite`

```rust
pub struct Reference { pub corpus: String, pub version: u32 }           // Ord, Hash
pub struct Component { pub reference: Reference, pub profile: CorpusProfile }
pub enum Processing { MustMatch, MayDiffer }
pub struct Member { /* component(), given() -> Option<f64>, weight() -> Option<f64> */ }
pub struct Composite;                                                    // Debug, Clone, PartialEq
impl Composite {
    pub fn sum(components: Vec<Component>) -> Result<Self, CompositeError>;
    pub fn mix(components: Vec<(Component, f64)>, processing: Processing) -> Result<Self, CompositeError>;
    pub fn members(&self) -> &[Member];                    // por referencia
    pub fn counts(&self) -> Option<&Counts>;               // solo en la suma directa
    pub fn family(&self, family: Family) -> Result<FamilyRates, Unavailable>;
    pub fn pattern(&self, family: Family, pattern: &[&str]) -> Result<Rates, WrongPatternLength>;
    pub fn lacking(&self, family: Family) -> Vec<&Reference>;  // quién impide la familia
    pub fn documents(&self) -> Option<u64>;                // con multiplicidad; None si no cabe
    pub fn unique_documents(&self) -> Option<u64>;         // de la unión; None si no es verificable
    pub fn uncertainty(&self) -> Uncertainty;
    pub fn has_coherent_folds(&self, folds: u32) -> bool;
    pub fn warnings(&self, thresholds: &Thresholds) -> Vec<CompositeWarning>;
}
pub struct FamilyRates { pub windows_per_grapheme: f64, pub patterns: BTreeMap<Pattern, Rates1> } // elige un nombre claro para tasa y fracción
pub struct Rates { pub per_grapheme: Result<f64, Unavailable>, pub share: Result<f64, Unavailable> }
#[non_exhaustive] pub enum CompositeError { NoComponents, Repeated(Reference), DifferentProcessing, InvalidWeight(Reference), NoPositiveWeight, EmptyWithWeight(Reference), CountOverflow } // Display en español
```

**Interviene** un componente si su peso es positivo (mezcla) o si tiene grafemas (suma directa).

- **Mezcla (METRICS §2):** `per_grapheme` = Σ wᵢCᵢ/Nᵢ; `share` = eso entre Σ wᵢTᵢ/Nᵢ, o `ZeroDenominator`. Los pesos dados son finitos y no negativos; `weight()` los da normalizados. Se dividen primero por el mayor, para que no desborden. Un peso positivo cuyo valor normalizado sea menor que `f64::MIN_POSITIVE` es `InvalidWeight`. −0 vale 0. Peso cero: no interviene en nada, pero se conserva como miembro.
- **Suma directa:** conteos enteros exactos, con las tasas calculadas de los totales; `given()` es `None` y `weight()` es Nᵢ/ΣN, o `None` si ΣN = 0. Todos los componentes deben tener reglas de procesamiento iguales.
- **Orden y nombres:** ni el orden de entrada ni las referencias cambian un solo bit de un resultado. Toda suma de `f64`, también la de los pesos, se hace de menor a mayor.
- **Familias (Q26):** disponible si la cuentan todos los que intervienen; si no interviene ninguno, si la cuentan todos los componentes. Si no, `FamilyNotCounted`, sin renormalizar. Los totales de una suma directa solo tienen las familias disponibles.
- **Reglas distintas (Q24):** en la mezcla, `MustMatch` da `DifferentProcessing` si difieren entre los que intervienen; `MayDiffer` las acepta y advierte.
- **Repetidos (Q27):** la misma referencia dos veces es `Repeated`, también con peso cero. El mismo documento en dos componentes se permite y se advierte. `unique_documents` cuenta la unión de los que intervienen (en la suma, de todos los componentes); `documents` igual.
- **Precedencia de errores:** el orden del enum.
- **Incertidumbre (Q28):** `Unavailable` si no interviene nadie, si alguno que interviene tiene M < 2 o si hay solapamiento conocido entre ellos; si no, `Exploratory` si alguno tiene M de 2 a 5 o el solapamiento no es verificable; si no, `Available`. Con un solo componente no hay solapamiento posible.
- **Pliegues (Q29):** `has_coherent_folds(F)`: interviene alguien, F ≥ 2, F ≤ K en todos, y o bien todos los K son iguales o F divide a todos.

## C. Advertencias (TP-025, provisional) — `zka_core::representativeness`

```rust
pub struct Thresholds { pub small_sample: u64, pub high_weight: f64, pub concentration: f64 } // Default: 10_000, 0.20, 0.50
pub enum Warning { SmallSample { graphemes: u64 }, HighConcentration { largest: u64, graphemes: u64 }, RepeatedDocuments { documents: u64, unique: u64 } }
impl CorpusProfile { pub fn warnings(&self, &Thresholds) -> Vec<Warning>; }
pub enum CompositeWarning {
    Component { reference: Reference, warning: Warning },
    SmallSampleHighWeight { reference: Reference, graphemes: u64, weight: f64 },
    DifferentProcessing,
    Overlap { one: Reference, other: Reference, documents: u64 },  // documentos distintos en común
    UnverifiableOverlap { reference: Reference },                  // no conserva huellas
}
```

- `SmallSample`: 0 < N < umbral. `HighConcentration`: mayor partición / N ≥ umbral. `RepeatedDocuments`: documentos > distintos.
- `SmallSampleHighWeight`: solo en la mezcla, 0 < N < umbral y peso normalizado ≥ umbral; se da además de `SmallSample`.
- Orden: por miembro (sus avisos en el orden del enum, después `SmallSampleHighWeight`), y luego `DifferentProcessing`, `Overlap` por parejas en orden y `UnverifiableOverlap`. Este último solo si intervienen dos o más. Solo se advierte de quien interviene.
- Son descriptivas: no bloquean ni cambian ningún resultado. La documentación dice que ninguna advertencia no significa «representativo».

## D. Almacén

Un compuesto guardado son referencias y pesos; nunca conteos.

```rust
impl Store {
    pub fn publish_composite(&mut self, name: &str, composite: &Composite) -> Result<u32, StoreError>;
    pub fn load_composite(&self, name: &str, version: u32) -> Result<Composite, StoreError>;
    pub fn list_composites(&self) -> Result<Vec<CompositeEntry>, StoreError>;
    pub fn rename_composite(&mut self, name: &str, new: &str) -> Result<(), StoreError>;
    pub fn delete_composite(&mut self, name: &str, version: u32) -> Result<(), StoreError>;
}
pub struct CompositeEntry { pub name: String, pub version: u32, pub mixed: bool, pub components: Vec<(Reference, Option<f64>)> }
```

- Mismas reglas de nombre, numeración, inmutabilidad y transacciones que los corpus, con un espacio de nombres propio.
- Publicar exige que cada referencia exista en este almacén y que su contenido sea el del componente (mismo resumen, sin contar la versión del programa); si no, `StoreError::ComponentMismatch(Reference)`.
- Borrar una versión de corpus que usa algún compuesto es `StoreError::InUse` y no cambia nada (Q18). Renombrar un corpus no rompe ni cambia sus compuestos.
- Pesos: los 64 bits del `f64` dado, BLOB big-endian. Se guarda también si se aceptaron reglas distintas.
- Cada versión de compuesto lleva su SHA-256 sobre modo, reglas distintas y, ordenados por el resumen del componente, resumen y peso. `load_composite`, `verify` y `back_up` lo comprueban; lo manipulado es `Corrupt`, incluidos pesos no válidos.
- `user_version` pasa a 2. Un almacén 1 es `Incompatible`: aún no hay ningún programa que los cree para el usuario.

## Valores esperados

Familias n1, n2 y skipgram 1, salvo que se diga otra cosa. `es`: documento `banana`. `en`: documento `abc`.

| Caso | Valor |
|---|---|
| mezcla es 1, en 1: `a` | tasa y fracción 5/12 |
| la misma, `an` | tasa 1/6, ventanas por grafema 3/4, fracción 2/9 |
| la misma, `zz` | 0 y 0 |
| suma es+en: `a`, `an` | 4/9; tasa 2/9, fracción 2/7 |
| `a` 12 % de 1.000.000 y 8 % de 100.000, pesos 50/50 | 10 % |
| los mismos, suma directa | 128000/1100000 = 11,63636364 % |
| duplicar un corpus (documentos repetidos) con pesos fijos | los mismos bits |
| pesos 7 y 3; 0,7 y 0,3 | normalizados 0,7 y 0,3 con error relativo ≤ 1e-15 |
| pesos 1e308 y 1e308; 5e-324 y 5e-324 | 0,5 y 0,5 |
| pesos 1 y 5e-324 | `InvalidWeight` del segundo |
| pesos NaN, −1, ∞ | `InvalidWeight` |
| pesos 0 y 0 | `NoPositiveWeight` |
| corpus vacío con peso 1; con peso 0 junto a otro con 1 | `EmptyWithWeight`; válido e igual al otro |
| suma de dos vacíos con n1 | N = 0, `a` con conteo 0, tasas `ZeroDenominator`, pesos `None` |
| documentos de un grafema, `a` y `b`, solo n2, mezcla | tasa 0, fracción `ZeroDenominator` |
| N = 9.999 y 10.000 | advierte; no advierte |
| N pequeño con pesos 1 y 4; 199 y 801 | advierte (0,2); no advierte |
| mayor partición 50 % | advierte |

Las comparaciones de `f64` con una fracción admiten un error relativo de 1e-14.
