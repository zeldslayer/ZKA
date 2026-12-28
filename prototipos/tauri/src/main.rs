//! PROTOTIPO de U12, desechable: ventana con Tauri + React.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod motor;

use std::time::Instant;

use serde::Serialize;
use tauri::{Manager, State, WebviewUrl, WebviewWindowBuilder};

struct Inicio(Instant);

#[derive(Serialize)]
struct Estado {
    milisegundos: u128,
    motor: String,
    procesos: Vec<motor::Proceso>,
}

/// La llama la ventana cuando ya se ve. Con `--probar ARCHIVO` se apunta el
/// estado y se cierra.
#[tauri::command(async)]
fn listo(app: tauri::AppHandle, inicio: State<Inicio>, version: String) -> Estado {
    let estado = Estado {
        milisegundos: inicio.0.elapsed().as_millis(),
        motor: version,
        procesos: motor::procesos(),
    };
    let argumentos: Vec<String> = std::env::args().collect();
    if let [_, orden, archivo] = argumentos.as_slice() {
        if orden == "--probar" {
            let texto = serde_json::to_string_pretty(&estado).expect("se puede escribir");
            std::fs::write(archivo, texto).expect("se puede guardar el resultado");
            app.exit(0);
        }
    }
    estado
}

fn main() {
    let inicio = Inicio(Instant::now());
    let datos = motor::preparar();
    tauri::Builder::default()
        .manage(inicio)
        .invoke_handler(tauri::generate_handler![listo])
        .setup(move |app| {
            WebviewWindowBuilder::new(app, "principal", WebviewUrl::default())
                .title("ZKA · prototipo Tauri")
                .inner_size(1280.0, 800.0)
                .data_directory(datos)
                .build()?;
            app.get_webview_window("principal").expect("recién creada").show()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("la ventana no arrancó");
}
