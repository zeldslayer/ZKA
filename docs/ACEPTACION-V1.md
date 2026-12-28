# Aceptación de V1 — informe trazable

Cada criterio de `norma/ACCEPTANCE.md` que toca a V1, con su prueba y su estado. Q38: una prueba obligatoria fallida, sin ejecutar o sin evidencia impide cerrar V1. La aceptación es del propietario (Q41).

**Resultado: V1 no se puede cerrar todavía.** Quedan tres evidencias que solo salen de un equipo real: Excel, T-101.1 en un Windows 10 limpio y las mediciones en el equipo del propietario.

Estados: **pasa** (prueba automática en Ubuntu y Windows, en cada subida), **comprobado** (hecho una vez, con la evidencia que se cita), **pendiente**.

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
| T-095.1 | `u4_partitions::the_partial_counts_add_up_to_the_aggregate` | pasa |
| T-095.2 | `u4_partitions::the_partition_does_not_depend_on_processing_or_encoding_forms` | pasa |
| T-095.3 | `u7_exchange::what_is_read_is_what_was_exported` | pasa |
| T-095.4 (bandera) | `u4_partitions::five_documents_report_their_real_occupation_and_one_is_not_enough` | pasa |
| T-100.1 | `t100_concordancia::every_count_matches_oxeylyzer`: seis familias, 3,87 millones de ventanas, sin diferencias | pasa |
| T-101.1 | Ver «Windows limpio» | **pendiente** |
| T-104.1 | `u4_partitions::folds_group_partitions_by_their_index_modulo_f`, `a_single_fold_is_the_aggregate_and_f_is_bounded_by_k` | pasa |
| T-104.2 | Pliegues iguales tras exportar e importar: `u7_exchange::what_is_read_is_what_was_exported` | pasa |
| T-104.3 | `u4_partitions::five_documents_report…` (M=5), `occupied_partitions_say_whether_uncertainty_can_be_estimated` (idénticos, M=1) | pasa |
| T-104.4 | `u7_exchange::what_is_read_is_what_was_exported` | pasa |
| T-104.5 | `u4_partitions::a_single_fold_is_the_aggregate_and_f_is_bounded_by_k`, `cross_validation_needs_two_folds_with_graphemes`; tamaños en `U8-U9.md` | pasa |
| T-105.1, 2 y 3 | `u4_partitions::the_partition_does_not_depend_on_processing_or_encoding_forms`, `identity::segments_are_normalized_before_hashing` | pasa |
| T-105.4 | `identity::fingerprints_match_the_table`, `partitions_match_the_table` (`["ab","c"]`, `["a","bc"]`, `["abc"]`) | pasa |
| T-105.5 | `u7_corrections::fingerprints_are_null_unless_asked_for_even_with_no_documents`; la reparación consta en `profile show` | pasa |

## Transversal

| Criterio | Evidencia | Estado |
|---|---|---|
| Importaciones no válidas, seguridad | `import`, `zka_import`, `u7_exchange`; 812 manipulaciones rechazadas (`U7.md`) | pasa |
| Migración | `u7_migration`; 1.500 interrupciones forzadas (`U7.md`) | pasa |
| Recuperación e integridad | `u4_store`, `zka_backup` | pasa |
| Español e inglés | `zka_lang`, `zka_messages` | pasa |
| Mover el proyecto y volver a abrirlo | `paquete/comprobar.ps1` | comprobado |
| Sin telemetría ni cuentas | `zka.exe` no nombra ninguna biblioteca de red de Windows; lo exige `ejecutable.yml` | comprobado |
| Python `csv` | 148 filas leídas; `U7.md` | comprobado |
| LibreOffice Calc | Las dos tablas de `excel\`: 148 filas, 6 columnas, suma 42, ninguna fórmula | comprobado |
| Excel | Propietario, `LEEME.txt` paso 4 | **pendiente** |
| Mediciones en el equipo del propietario (Q39) | Propietario, `comprobar.cmd` | **pendiente** |

## Windows limpio (T-101.1)

Se pide Windows 10 x64 limpio, sin red, con usuario estándar y sin herramientas instaladas.

Hecho en el Windows Server 2025 de GitHub: el paquete pasa las diez comprobaciones como administrador y también con un usuario estándar nuevo al que se le pone una regla de cortafuegos que bloquea la salida (no se ha verificado que la regla actúe). El programa no nombra el runtime de Visual C++ ni ninguna DLL que Windows no traiga.

No equivale a T-101.1: no es Windows 10, no está limpio y tiene Rust, Python y el runtime de C++. Hace falta ejecutar `comprobar.cmd` en un equipo o máquina virtual que cumpla las condiciones; `resultado.txt` las deja anotadas.
