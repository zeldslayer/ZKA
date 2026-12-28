//! PROTOTIPO de U12, desechable: ventana con Tauri + React. Aquí solo se pasan
//! órdenes a `comun`. Los comandos son `async`: no corren en el hilo de la
//! ventana.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod motor;

use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use comun::{
    Capa, Columna, Estado, Fila, Medidas, Mesa, Nivel, Resultados, Tabla, Tarea, Teclado, Ventana,
    Vista,
};
use serde::{Deserialize, Serialize};
use tauri::{Manager, State, WebviewUrl, WebviewWindowBuilder};

const DURACION_DE_LA_TAREA: Duration = Duration::from_secs(10);

struct Programa {
    inicio: Instant,
    /// Milisegundos hasta que se vio la ventana.
    arranque: OnceLock<u64>,
    mesa: Mutex<Mesa>,
    tabla: Arc<OnceLock<Tabla>>,
    halladas: Mutex<Vec<u32>>,
    tarea: Mutex<Option<Tarea>>,
}

impl Programa {
    fn tabla(&self) -> &Tabla {
        self.tabla.get_or_init(Tabla::nueva)
    }

    fn medir(&self) -> Medidas {
        let ahora = || self.inicio.elapsed().as_millis() as u64;
        Medidas::tomar(*self.arranque.get_or_init(ahora))
    }
}

#[derive(Deserialize)]
#[serde(tag = "que", rename_all = "lowercase")]
enum Orden {
    Ver,
    Teclado { teclado: Teclado },
    Capa { capa: Capa },
    Nivel { nivel: Nivel },
    Cambiar { a: String, b: String },
    Deshacer,
    Rehacer,
    Reiniciar,
}

#[derive(Serialize)]
struct Pantalla {
    vista: Vista,
    resultados: Resultados,
}

#[tauri::command(async)]
fn mesa(programa: State<Programa>, orden: Orden, giro: f64) -> Result<Pantalla, String> {
    let mut mesa = programa.mesa.lock().map_err(|e| e.to_string())?;
    match orden {
        Orden::Ver => {}
        Orden::Teclado { teclado } => mesa.elegir_teclado(teclado),
        Orden::Capa { capa } => mesa.elegir_capa(capa),
        Orden::Nivel { nivel } => mesa.elegir_nivel(nivel),
        Orden::Cambiar { a, b } => mesa.intercambiar(&a, &b)?,
        Orden::Deshacer => {
            mesa.deshacer();
        }
        Orden::Rehacer => {
            mesa.rehacer();
        }
        Orden::Reiniciar => mesa.reiniciar(),
    }
    Ok(Pantalla {
        vista: mesa.vista(giro),
        resultados: mesa.resultados().clone(),
    })
}

/// Busca y ordena; devuelve cuántas filas quedan.
#[tauri::command(async)]
fn buscar(programa: State<Programa>, texto: String, columna: Columna, descendente: bool) -> usize {
    let halladas = programa.tabla().consultar(&texto, columna, descendente);
    let cuantas = halladas.len();
    *programa.halladas.lock().expect("sin pánicos") = halladas;
    cuantas
}

#[tauri::command(async)]
fn filas(programa: State<Programa>, desde: usize, hasta: usize) -> Vec<Fila> {
    let halladas = programa.halladas.lock().expect("sin pánicos");
    let hasta = hasta.min(halladas.len());
    let rango = &halladas[desde.min(hasta)..hasta];
    programa.tabla().filas(rango).into_iter().cloned().collect()
}

#[derive(Serialize)]
struct Avance {
    estado: Estado,
    progreso: f32,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Mando {
    Iniciar,
    Cancelar,
    Mirar,
}

/// `None` si no se ha iniciado nunca.
#[tauri::command(async)]
fn tarea(programa: State<Programa>, mando: Mando) -> Option<Avance> {
    let mut tarea = programa.tarea.lock().expect("sin pánicos");
    match mando {
        Mando::Iniciar => *tarea = Some(Tarea::iniciar(DURACION_DE_LA_TAREA)),
        Mando::Cancelar => {
            if let Some(tarea) = tarea.as_ref() {
                tarea.cancelar();
            }
        }
        Mando::Mirar => {}
    }
    tarea.as_ref().map(|tarea| Avance {
        estado: tarea.estado(),
        progreso: tarea.progreso(),
    })
}

#[derive(Serialize)]
struct Pie {
    #[serde(flatten)]
    medidas: Medidas,
    motor: String,
    ruta: String,
}

#[tauri::command(async)]
fn medidas(programa: State<Programa>, version: String) -> Pie {
    Pie {
        medidas: programa.medir(),
        motor: version,
        ruta: motor::ruta(),
    }
}

/// La llama la ventana cuando ya se ve. Con `--probar ARCHIVO` se apuntan las
/// medidas y se cierra.
#[tauri::command(async)]
fn listo(app: tauri::AppHandle, programa: State<Programa>, version: String) -> Pie {
    let pie = medidas(programa, version);
    let argumentos: Vec<String> = std::env::args().collect();
    if let [_, orden, archivo] = argumentos.as_slice() {
        if orden == "--probar" {
            let texto = serde_json::to_string_pretty(&pie).expect("se puede escribir");
            std::fs::write(archivo, texto).expect("se puede guardar el resultado");
            app.exit(0);
        }
    }
    pie
}

#[tauri::command(async)]
fn texto_medidas(programa: State<Programa>, motor: String, ventana: Ventana) -> String {
    programa.medir().texto(&motor, &ventana)
}

fn main() {
    let inicio = Instant::now();
    let datos = motor::preparar();
    let tabla = Arc::new(OnceLock::new());
    // La tabla se inventa aparte para no retrasar la ventana.
    let aparte = Arc::clone(&tabla);
    std::thread::spawn(move || {
        aparte.get_or_init(Tabla::nueva);
    });
    tauri::Builder::default()
        .manage(Programa {
            inicio,
            arranque: OnceLock::new(),
            mesa: Mutex::new(Mesa::nueva()),
            tabla,
            halladas: Mutex::default(),
            tarea: Mutex::default(),
        })
        .invoke_handler(tauri::generate_handler![
            mesa,
            buscar,
            filas,
            tarea,
            medidas,
            listo,
            texto_medidas
        ])
        .setup(move |app| {
            WebviewWindowBuilder::new(app, "principal", WebviewUrl::default())
                .title("ZKA · prototipo Tauri")
                .inner_size(1280.0, 720.0)
                .additional_browser_args(motor::OPCIONES)
                .data_directory(datos)
                .build()?;
            app.get_webview_window("principal")
                .expect("recién creada")
                .show()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("la ventana no arrancó");
}
