use std::time::{Duration, Instant};

use comun::{Estado, Tarea};

fn esperar(tarea: &Tarea, limite: Duration) -> Estado {
    let desde = Instant::now();
    while tarea.estado() == Estado::Corriendo && desde.elapsed() < limite {
        std::thread::sleep(Duration::from_millis(5));
    }
    tarea.estado()
}

#[test]
fn avanza_en_otro_hilo_y_termina() {
    let tarea = Tarea::iniciar(Duration::from_millis(200));
    assert_eq!(tarea.estado(), Estado::Corriendo);
    assert!(tarea.progreso() < 1.0);
    assert_eq!(esperar(&tarea, Duration::from_secs(5)), Estado::Terminada);
    assert_eq!(tarea.progreso(), 1.0);
}

#[test]
fn cancelar_para_la_tarea() {
    let tarea = Tarea::iniciar(Duration::from_secs(10));
    tarea.cancelar();
    assert_eq!(esperar(&tarea, Duration::from_secs(1)), Estado::Cancelada);
    let parada = tarea.progreso();
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(tarea.progreso(), parada);
    assert!(parada < 1.0);
}
