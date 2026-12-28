//! La tabla grande de demostración: filas inventadas y siempre iguales.

use zka_core::keyboard::{Fingering, Keyboard, Legend, Letters, Preset};

const FILAS: usize = 100_000;
const ALFABETO: &str = "abcdefghijklmnñopqrstuvwxyz";

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Columna {
    Patron,
    Apariciones,
    Porcentaje,
    Dedos,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Fila {
    pub patron: String,
    pub apariciones: u32,
    /// Sobre las apariciones de todas las filas, en %.
    pub porcentaje: f64,
    pub porcentaje_texto: String,
    /// Los dedos de cada letra, como `LP-LM`.
    pub dedos: String,
}

pub struct Tabla {
    filas: Vec<Fila>,
}

impl Default for Tabla {
    fn default() -> Self {
        Self::nueva()
    }
}

/// xorshift64: basta para inventar siempre lo mismo.
fn azar(estado: &mut u64) -> u64 {
    *estado ^= *estado << 13;
    *estado ^= *estado >> 7;
    *estado ^= *estado << 17;
    *estado
}

fn dedo_de(teclado: &Keyboard, letra: char) -> &'static str {
    let escrita = Legend::Text(letra.to_string());
    let tecla = teclado
        .keys()
        .iter()
        .find(|t| teclado.legend(&t.id) == Some(&escrita));
    let dedo = tecla.and_then(|t| teclado.finger(&t.id));
    dedo.expect("toda letra está en el ISO español").code()
}

impl Tabla {
    pub fn nueva() -> Self {
        let (iso, _) = Preset::Iso
            .build(Letters::Spanish, Fingering::Traditional)
            .expect("preajuste");
        let letras: Vec<(char, &str)> = ALFABETO.chars().map(|c| (c, dedo_de(&iso, c))).collect();
        let mut estado = 0x5EED_u64;
        let inventadas: Vec<(Vec<usize>, u32)> = (0..FILAS)
            .map(|_| {
                let largo = 2 + azar(&mut estado) % 3;
                let patron = (0..largo)
                    .map(|_| (azar(&mut estado) % letras.len() as u64) as usize)
                    .collect();
                // Pocos patrones muy frecuentes y muchos raros.
                let apariciones = 1 + (1_000_000 / (1 + azar(&mut estado) % 10_000)) as u32;
                (patron, apariciones)
            })
            .collect();
        let total: u64 = inventadas.iter().map(|f| u64::from(f.1)).sum();
        let filas = inventadas
            .into_iter()
            .map(|(patron, apariciones)| {
                let porcentaje = f64::from(apariciones) * 100.0 / total as f64;
                Fila {
                    patron: patron.iter().map(|&i| letras[i].0).collect(),
                    apariciones,
                    porcentaje,
                    porcentaje_texto: format!("{porcentaje:.4} %").replace('.', ","),
                    dedos: patron
                        .iter()
                        .map(|&i| letras[i].1)
                        .collect::<Vec<_>>()
                        .join("-"),
                }
            })
            .collect();
        Self { filas }
    }

    pub fn consultar(&self, texto: &str, columna: Columna, descendente: bool) -> Vec<u32> {
        let buscado = texto.trim().to_lowercase();
        let mut indices: Vec<u32> = (0..self.filas.len() as u32)
            .filter(|&i| self.filas[i as usize].patron.contains(&buscado))
            .collect();
        // `~` va detrás de la z: la ñ queda entre la n y la o. Orden estable.
        let letras = |f: &Fila| f.patron.replace('ñ', "n~");
        indices.sort_by(|&a, &b| {
            let (x, y) = (&self.filas[a as usize], &self.filas[b as usize]);
            let orden = match columna {
                Columna::Patron => letras(x).cmp(&letras(y)),
                Columna::Apariciones | Columna::Porcentaje => x.apariciones.cmp(&y.apariciones),
                Columna::Dedos => x.dedos.cmp(&y.dedos),
            };
            if descendente {
                orden.reverse()
            } else {
                orden
            }
        });
        indices
    }

    pub fn filas(&self, indices: &[u32]) -> Vec<&Fila> {
        indices.iter().map(|&i| &self.filas[i as usize]).collect()
    }
}
