//! PROTOTIPO de U12, desechable: lo que no es dibujar, común a las dos ventanas.

mod medidas;
mod mesa;
mod tabla;
mod tarea;
mod texto;

pub use medidas::{Medidas, Proceso, Ventana};
pub use mesa::{
    Capa, Carga, Cifra, Clase, Grupo, Mesa, Nivel, Resultados, Tecla, Teclado, Vista, GIRO_MAXIMO,
};
pub use tabla::{Columna, Fila, Tabla};
pub use tarea::{Estado, Tarea};
pub use texto::TEXTO;
