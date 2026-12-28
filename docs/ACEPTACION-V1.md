# Aceptación de V1 — informe trazable

Cada criterio de `norma/ACCEPTANCE.md` que toca a V1, con su prueba y su estado. Q38: una prueba obligatoria fallida, sin ejecutar o sin evidencia impide cerrar V1. La aceptación es del propietario (Q41).

**Resultado: V1 aceptada por el propietario (Q81, 2026-12-28)**, con los límites de `U1.md` a `U8-U9.md`. T-101.1 se cierra por excepción (Q79), no como prueba superada.

Estados: **pasa** (prueba automática en Ubuntu y Windows, en cada subida), **comprobado** (hecho una vez, con la evidencia que se cita), **pendiente** y **excepción** (no hecho entero; el propietario lo acepta así).

T-103, T-106 y T-108 comprueban la especificación, no el programa, y no entran aquí.

## Corpus

| Criterio | Prueba | Estado |
|---|---|---|
| banana | `statistics::banana_ngrams_match_the_specification`, `banana_skipgrams_match_the_specification` | pasa |
| Documentos ab y cd; segmentos ab y cd | `statistics::ngrams_never_cross_documents_or_segments`, `corpus::documents_and_segments_never_merge` | pasa |
| Coma Preserve, Remove, Boundary | `corpus::comma_is_preserved_removed_or_turned_into_a_boundary` | pasa |
| é compuesta y descompuesta; e/é, e/E | `corpus::canonical_equivalents_become_the_same_graphemes_and_distinctions_survive` | pasa |
| CRLF, CR, LF; BOM | `corpus::line_endings_are_normalized_to_a_single_line_feed`, `import::only_one_leading_utf8_mark_is_removed` | pasa |
| Texto dividido en bloques | `import::utf8_is_read_literally_regardless_of_read_sizes`, `analyze::streaming_equals_the_reference_on_difficult_texts` | pasa |
| Corpus vacío o de un grafema | `statistics::zero_unknown_and_undefined_are_distinct`, `cli::empty_text_is_a_valid_corpus_without_patterns` | pasa |
| Perfil sin trigramas | `u5_composite::a_family_needs_every_component_that_takes_part`, `zka_stats::an_uncounted_family_is_missing_and_an_empty_one_has_no_rows` | pasa |
| Mezcla 1 M a 12 % y 100 k a 8 % | `u5_composite::fixed_weights_and_sizes_give_different_results` | pasa |
| Duplicar tamaño con pesos fijos | `u5_composite::repeating_documents_in_a_corpus_changes_no_bit_of_a_mix` | pasa |
| Exportación y reimportación | `u7_exchange::what_is_read_is_what_was_exported`, `zka_exchange::an_exported_file_is_imported_into_another_project` | pasa |
| Búsqueda, filtros, orden, 8 decimales | `zka_stats`, `zka_rounding` | pasa |
| CSV, TSV, JSON, HTML | `zka_export`, `zka_exchange`, `zka_report` | pasa |
| Archivos grandes sin cargarlos en memoria | `U8-U9.md`, «Mediciones» | comprobado |
| No se conservan textos | Por diseño: el almacén no tiene dónde guardarlos (`U4.md`) | comprobado |

## Identificados

| ID | Prueba | Estado |
|---|---|---|
| T-095.1 | `u4_partitions::partitions_and_folds_add_up_to_the_aggregate_in_every_family` | pasa |
| T-095.2 | `u4_partitions::the_partition_does_not_depend_on_processing_or_encoding_forms` | pasa |
| T-095.3 | `u7_exchange::what_is_read_is_what_was_exported`, `an_import_reproduces_the_composite_and_reuses_what_is_there` | pasa |
| T-095.4 (bandera) | `u4_partitions::five_documents_report_their_real_occupation_and_one_is_not_enough` | pasa |
| T-100.1 | `t100_concordancia::every_count_matches_oxeylyzer`: seis familias, 3,87 millones de ventanas, sin diferencias | pasa |
| T-101.1 | Ver «Windows limpio» | **excepción (Q79)** |
| T-104.1 | `u4_partitions::partitions_and_folds_add_up_to_the_aggregate_in_every_family`, `folds_group_partitions_by_their_index_modulo_f` | pasa |
| T-104.2 | Pliegues iguales tras exportar e importar: `u7_exchange::what_is_read_is_what_was_exported` | pasa |
| T-104.3 | `u4_partitions::five_documents_report…` (M=5), `occupied_partitions_say_whether_uncertainty_can_be_estimated` (idénticos, M=1) | pasa |
| T-104.4 | K, índices vacíos y parciales: `u7_exchange::what_is_read_is_what_was_exported`. F se muestra en `profile show` y no se guarda: se recalcula con cualquier valor (Q76). `zka_profile::validation_folds_are_shown_with_their_real_sizes` | pasa |
| T-104.5 | `u4_partitions::a_single_fold_is_the_aggregate_and_f_is_bounded_by_k`, `cross_validation_needs_two_folds_with_graphemes`. `zka_profile::validation_folds_are_shown_with_their_real_sizes` | pasa |
| T-105.1, 2 y 3 | `u4_partitions::the_partition_does_not_depend_on_processing_or_encoding_forms`, `identity::segments_are_normalized_before_hashing` | pasa |
| T-105.4 | `identity::fingerprints_match_the_table`, `partitions_match_the_table` (`["ab","c"]`, `["a","bc"]`, `["abc"]`) | pasa |
| T-105.5 | `zka_exchange::a_profile_is_exported_and_says_what_the_file_holds`, `u7_corrections::fingerprints_are_null_unless_asked_for_even_with_no_documents`, `zka_profile::an_accepted_invalid_encoding_is_recorded` | pasa |

## Transversal

| Criterio | Evidencia | Estado |
|---|---|---|
| Importaciones no válidas, seguridad | `import`, `zka_import`, `u7_exchange`; 812 manipulaciones rechazadas (`U7.md`) | pasa |
| Migración | `u7_migration`; 1.500 interrupciones forzadas (`U7.md`) | pasa |
| Recuperación e integridad | `u4_store`, `zka_backup` | pasa |
| Español e inglés | `zka_lang`, `zka_messages` | pasa |
| Mover el proyecto y volver a abrirlo | Entre carpetas, `paquete/comprobar.ps1`. Entre equipos, el propietario el 2026-12-28: mismas cifras y sin crear otro proyecto. El respaldo ZIP se restaura en otro proyecto | comprobado |
| Sin telemetría ni cuentas | `zka.exe` no nombra ninguna biblioteca de red de Windows; lo exige `ejecutable.yml` | comprobado |
| Python `csv` | 148 filas leídas; `U7.md` | comprobado |
| LibreOffice Calc | Las dos tablas de `excel\`: 148 filas, 6 columnas, suma 42, ninguna fórmula | comprobado |
| Excel | Prueba del propietario, 2026-12-28: columnas, patrones, acentos y emoji bien, sin fórmulas ni fechas; porcentajes mal. Corregido (Q78) y confirmado por el propietario el mismo día. Ver «Excel» | comprobado |
| Mediciones con hardware y corpus reales (Q39) | `U8-U9.md`, «Mediciones»: 100.000 líneas del propietario | comprobado |

## Excel

El Excel del propietario separa columnas con `;` y usa el punto como decimal y la coma para los miles, como es habitual en Perú.

- `punto-decimal.csv` (`,` y punto): todo queda en la columna A.
- `coma-decimal.csv` (`;` y coma): cada dato va a su columna, pero `19,04761905` se lee como 1.904.761.905. Excel no avisa.

Faltaba la combinación `;` con punto. Desde Q78 se pide con `--delimiter semicolon --decimal-separator point` (`zka_export::a_semicolon_file_can_use_decimal_points`), y el paquete lleva `punto-y-coma-punto-decimal.csv` para comprobarlo. En el Excel del propietario cada dato va a su columna y los porcentajes son correctos: 19,05 %, 9,52 %, 4,76 % y 2,38 % en `n1`. La guía recomendaba la coma decimal como lo normal en español: ahora enseña a mirar los separadores del equipo y a comprobar un porcentaje.

## Windows limpio (T-101.1)

Se pide Windows 10 x64 limpio, sin red, con usuario estándar y sin herramientas instaladas.

Hecho en el Windows Server 2025 de GitHub: el paquete pasa las diez comprobaciones como administrador y también con un usuario estándar nuevo al que se le pone una regla de cortafuegos que bloquea la salida (no se ha verificado que la regla actúe). El programa no nombra el runtime de Visual C++ ni ninguna DLL que Windows no traiga.

Hecho por el propietario el 2026-12-28 en un Windows 10 Pro real (22H2, 64 bits), sin permisos elevados: las once comprobaciones, bien.

| Condición | Equipo del propietario | GitHub |
|---|---|---|
| Windows 10 x64 | sí | no |
| Usuario estándar | sin elevar; no consta si la cuenta es de administrador | sí |
| Sin red | no | regla de bloqueo sin verificar |
| Limpio, sin herramientas | no: Python y runtime de Visual C++ | no |

Ninguna de las dos cumple T-101.1 entera. El propietario acepta la excepción (Q79): hay que hacer la prueba antes de dar ZKA a otras personas. Lo que queda sin observar es que funcione sin el runtime de C++ y sin red en un Windows 10; `ejecutable.yml` comprueba en cada paquete que `zka.exe` no nombra ni ese runtime ni bibliotecas de red.
