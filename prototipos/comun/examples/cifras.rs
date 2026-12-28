//! Las cifras de `comun`, para compararlas con `zka`:
//! `cargo run --example cifras -- ID1 ID2` escribe en JSON los resultados de
//! ISO y ErgoDox antes y después de intercambiar esas dos teclas (capa base);
//! `cargo run --example cifras -- guardar CARPETA [ID1 ID2]` guarda los
//! teclados (`to_json`) y el texto.

use std::error::Error;
use std::path::Path;

use comun::{Mesa, Teclado, TEXTO};
use serde_json::{json, Map};

const TECLADOS: [(&str, Teclado); 2] = [("iso", Teclado::Iso), ("ergodox", Teclado::Ergodox)];

fn main() -> Result<(), Box<dyn Error>> {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    let argumentos: Vec<&str> = argumentos.iter().map(String::as_str).collect();
    let mut mesa = Mesa::nueva();
    match argumentos.as_slice() {
        ["guardar", carpeta, ids @ ..] if ids.is_empty() || ids.len() == 2 => {
            let carpeta = Path::new(carpeta);
            std::fs::create_dir_all(carpeta)?;
            std::fs::write(carpeta.join("texto.txt"), TEXTO)?;
            for (nombre, teclado) in TECLADOS {
                mesa.elegir_teclado(teclado);
                let archivo = carpeta.join(format!("{nombre}.json"));
                std::fs::write(archivo, mesa.teclado_json())?;
                if let [a, b] = ids {
                    mesa.intercambiar(a, b)?;
                    let archivo = carpeta.join(format!("{nombre}-despues.json"));
                    std::fs::write(archivo, mesa.teclado_json())?;
                }
            }
        }
        [a, b] => {
            let mut todo = Map::new();
            for (nombre, teclado) in TECLADOS {
                mesa.elegir_teclado(teclado);
                let antes = mesa.resultados().clone();
                mesa.intercambiar(a, b)?;
                let despues = mesa.resultados();
                todo.insert(nombre.into(), json!({"antes": antes, "despues": despues}));
            }
            println!("{}", serde_json::to_string_pretty(&todo)?);
        }
        _ => return Err("uso: cifras ID1 ID2 | cifras guardar CARPETA [ID1 ID2]".into()),
    }
    Ok(())
}
