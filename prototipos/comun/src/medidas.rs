//! Lo que se mide del programa.

use std::path::Path;

use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

#[derive(Debug, Clone, serde::Serialize)]
pub struct Proceso {
    pub ruta: String,
    pub megas: u64,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Medidas {
    /// Desde el inicio hasta que se vio la ventana.
    pub milisegundos: u64,
    /// La suma de todos los procesos; la memoria compartida cuenta en cada uno.
    pub megas: u64,
    pub procesos: Vec<Proceso>,
}

/// Lo que solo sabe la ventana.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct Ventana {
    /// El mayor tiempo entre dos cuadros de los últimos 5 segundos.
    pub peor_cuadro_ms: Option<f64>,
    /// 1.5 es 150 %.
    pub escala: f64,
    pub ancho: u32,
    pub alto: u32,
}

/// Este programa y los que cuelgan de él.
fn procesos() -> Vec<Proceso> {
    let Ok(mut sistema) = System::new() else {
        return Vec::new();
    };
    let pedir = ProcessRefreshKind::nothing()
        .with_memory()
        .with_exe(UpdateKind::Always);
    sistema.refresh_processes_specifics(ProcessesToUpdate::All, true, pedir);
    let Ok(yo) = sysinfo::get_current_pid() else {
        return Vec::new();
    };
    let mio = |mut pid| loop {
        if pid == yo {
            return true;
        }
        match sistema.process(pid).and_then(|proceso| proceso.parent()) {
            Some(padre) if padre != pid => pid = padre,
            _ => return false,
        }
    };
    let todos = sistema.processes().iter().filter(|(pid, _)| mio(**pid));
    todos
        .filter(|(_, proceso)| proceso.thread_kind().is_none())
        .map(|(_, proceso)| Proceso {
            ruta: proceso
                .exe()
                .unwrap_or(Path::new("?"))
                .display()
                .to_string(),
            megas: proceso.memory() / 1_048_576,
        })
        .collect()
}

impl Medidas {
    pub fn tomar(milisegundos: u64) -> Self {
        let procesos = procesos();
        Self {
            milisegundos,
            megas: procesos.iter().map(|p| p.megas).sum(),
            procesos,
        }
    }

    /// Lo que da «Copiar medidas»: sin rutas ni nombres del equipo.
    pub fn texto(&self, motor: &str, ventana: &Ventana) -> String {
        let cuadro = ventana
            .peor_cuadro_ms
            .map_or_else(|| "no disponible".to_owned(), |ms| format!("{ms:.0} ms"));
        // Sin procesos, la memoria no es cero: no se sabe.
        let memoria = if self.megas == 0 {
            "no disponible".to_owned()
        } else {
            format!("{} MB", self.megas)
        };
        format!(
            "Motor: {motor}\nArranque: {} ms\nMemoria: {memoria}\n\
             Peor cuadro (5 s): {cuadro}\nEscala: {:.0} %\nVentana: {} × {}",
            self.milisegundos,
            ventana.escala * 100.0,
            ventana.ancho,
            ventana.alto
        )
    }
}
