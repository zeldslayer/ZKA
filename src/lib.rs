//! Núcleo de Zeldslayer Keyboard Analyzer.
//!
//! - U1, referencia: [`corpus::process`] y después [`statistics::count`].
//! - U2: [`import`] convierte bytes en texto y analiza archivos sin retenerlo.
//! - U3: identidad documental y perfil estadístico de un corpus.
//! - U4: particiones, pliegues, corpus de archivos, líneas y texto manual, y
//!   [`store`], que guarda los perfiles en disco.
//! - U5: [`composite`], mezcla y suma directa de corpus, y
//!   [`representativeness`], advertencias descriptivas.
//! - U7: [`exchange`], intercambio de corpus y compuestos, y [`external`],
//!   tablas de frecuencias ajenas.
//! - U10: [`keyboard`], teclados: forma, dedos, letras, KLE y SVG.
//! - U11: en [`keyboard`], niveles, capas, teclas muertas y funciones;
//!   [`evaluation`], rutas y métricas de un teclado con un texto.
//! - U13: [`presentation`], cómo se nombra y se escribe cada cifra;
//!   [`explore`], la estadística de lo guardado; [`files`], escribir e importar.
//!
//! El núcleo prioriza la corrección verificable sobre el rendimiento (Q8).

pub mod composite;
pub mod corpus;
pub mod effort;
pub mod evaluation;
pub mod exchange;
pub mod explore;
pub mod external;
mod figures;
pub mod files;
pub mod identity;
pub mod import;
pub mod keyboard;
pub mod presentation;
pub mod profile;
pub mod representativeness;
pub mod statistics;
pub mod store;
