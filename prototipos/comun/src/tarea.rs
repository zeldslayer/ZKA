//! La tarea larga de demostración: otro hilo, con avance y cancelación.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

const PASOS: u32 = 200;

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Estado {
    Corriendo,
    Terminada,
    Cancelada,
}

#[derive(Default)]
struct Marcas {
    pasos: AtomicU32,
    cancelada: AtomicBool,
}

/// Al soltarla se cancela.
pub struct Tarea {
    marcas: Arc<Marcas>,
}

impl Tarea {
    pub fn iniciar(duracion: Duration) -> Self {
        let marcas = Arc::new(Marcas::default());
        let suyas = Arc::clone(&marcas);
        std::thread::spawn(move || {
            for _ in 0..PASOS {
                std::thread::sleep(duracion / PASOS);
                if suyas.cancelada.load(Ordering::Relaxed) {
                    return;
                }
                suyas.pasos.fetch_add(1, Ordering::Relaxed);
            }
        });
        Self { marcas }
    }

    pub fn estado(&self) -> Estado {
        if self.marcas.pasos.load(Ordering::Relaxed) == PASOS {
            Estado::Terminada
        } else if self.marcas.cancelada.load(Ordering::Relaxed) {
            Estado::Cancelada
        } else {
            Estado::Corriendo
        }
    }

    /// De 0 a 1.
    pub fn progreso(&self) -> f32 {
        self.marcas.pasos.load(Ordering::Relaxed) as f32 / PASOS as f32
    }

    pub fn cancelar(&self) {
        self.marcas.cancelada.store(true, Ordering::Relaxed);
    }
}

impl Drop for Tarea {
    fn drop(&mut self) {
        self.cancelar();
    }
}
