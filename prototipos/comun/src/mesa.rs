//! El teclado a la vista, sus cambios y sus resultados.

use std::time::Instant;

use serde::{Deserialize, Serialize};
use zka_core::corpus::{process, Document, Profile};
use zka_core::evaluation::{analyze, Analysis, Fraction, Frequencies, Metric, Options};
use zka_core::import::{extract, EncodingChoice, InvalidPolicy};
use zka_core::keyboard::{
    Finger, Fingering, Function, Keyboard, Legend, Letters, Level, Preset, Slot,
};
use zka_core::statistics::{count, Counts, Family};

use crate::TEXTO;

/// La capa de demostración, tal como la nombra el teclado.
const NUMEROS: &str = "numeros";
/// Giro máximo de cada mitad, en grados.
pub const GIRO_MAXIMO: f64 = 30.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Teclado {
    Iso,
    Ergodox,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Capa {
    Base,
    Numeros,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Nivel {
    Normal,
    Shift,
    AltGr,
    ShiftAltGr,
}

impl Nivel {
    fn de_zka(self) -> Level {
        Level::ALL[self as usize]
    }
}

/// Qué clase de cosa lleva una tecla.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Clase {
    Letra,
    Muerta,
    Funcion,
    Rotulo,
}

/// Una tecla, en unidades de una tecla normal; `y` crece hacia abajo.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tecla {
    pub id: String,
    /// Centro.
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    /// Segundo rectángulo `[x, y, ancho, alto]` desde la esquina superior
    /// izquierda del primero.
    pub extra: Option<[f64; 4]>,
    /// Grados sobre su centro, en el sentido del reloj.
    pub giro: f64,
    /// Índice en [`Vista::grupos`]: 0 izquierda o entero, 1 derecha.
    pub grupo: usize,
    /// Lo que escribe o hace en la capa y el nivel a la vista.
    pub texto: Option<String>,
    pub clase: Option<Clase>,
    /// `LP`, `LR`, `LM`, `LI`, `LT`, `RT`, `RI`, `RM`, `RR` o `RP`.
    pub dedo: Option<&'static str>,
    /// Parte de las pulsaciones que hace la tecla, en %.
    pub carga: Option<f64>,
    pub carga_texto: Option<String>,
    /// La carga respecto a la tecla más cargada, de 0 a 1.
    pub intensidad: f64,
}

/// Una mitad (o el teclado entero): gira `angulo` grados sobre `pivote`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Grupo {
    pub pivote: [f64; 2],
    pub angulo: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Vista {
    pub teclado: Teclado,
    pub capa: Capa,
    pub nivel: Nivel,
    pub teclas: Vec<Tecla>,
    pub grupos: Vec<Grupo>,
    /// `[x0, y0, x1, y1]` de todo, ya girado.
    pub limites: [f64; 4],
    pub puede_deshacer: bool,
    pub puede_rehacer: bool,
}

/// Un porcentaje con sus sucesos.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Cifra {
    pub parte: f64,
    pub total: f64,
    /// En %.
    pub valor: f64,
    pub texto: String,
    /// Puntos respecto al principio.
    pub diferencia: Option<f64>,
    pub diferencia_texto: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Carga {
    pub dedo: &'static str,
    pub nombre: &'static str,
    pub cifra: Option<Cifra>,
}

/// `None` es «no disponible», nunca cero.
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
pub struct Resultados {
    pub sfb: Option<Cifra>,
    pub alternancia: Option<Cifra>,
    pub cobertura: Option<Cifra>,
    pub dedos: Vec<Carga>,
    /// Lo que ha tardado el análisis.
    pub milisegundos: f64,
}

impl Resultados {
    /// Todo menos lo que ha tardado, para comparar.
    pub fn cifras(&self) -> Self {
        Self {
            milisegundos: 0.0,
            ..self.clone()
        }
    }
}

const DEDOS: [&str; 10] = [
    "Meñique izq.",
    "Anular izq.",
    "Corazón izq.",
    "Índice izq.",
    "Pulgar izq.",
    "Pulgar der.",
    "Índice der.",
    "Corazón der.",
    "Anular der.",
    "Meñique der.",
];

/// El texto se cuenta una sola vez, leído como lo leería `zka`.
fn contar() -> Counts {
    let importar = zka_core::import::Options {
        encoding: EncodingChoice::Automatic,
        invalid: InvalidPolicy::Reject,
        max_text_bytes: usize::MAX,
    };
    let leido = extract(TEXTO.as_bytes(), &importar).expect("el texto es UTF-8");
    let documento = Document::from_segments(leido.segments);
    let familias = [Family::Unigrams, Family::Bigrams, Family::Trigrams];
    count(&process(&[documento], &Profile::default()), &familias).expect("cabe")
}

/// Dos decimales y coma, como `zka` en español.
pub(crate) fn decimal(valor: f64) -> String {
    format!("{valor:.2}").replace('.', ",")
}

fn cifra(hallada: Option<Fraction>, antes: Option<&Cifra>) -> Option<Cifra> {
    let fraccion = hallada?;
    let valor = fraccion.ratio()? * 100.0;
    let diferencia = antes.map(|a| valor - a.valor);
    Some(Cifra {
        parte: fraccion.part.value(),
        total: fraccion.whole.value(),
        valor,
        texto: format!("{} %", decimal(valor)),
        diferencia,
        diferencia_texto: diferencia.map(|d| {
            let signo = match format!("{d:.2}").as_str() {
                "0.00" | "-0.00" => return "0,00".to_owned(),
                _ if d > 0.0 => "+",
                _ => "−",
            };
            format!("{signo}{}", decimal(d.abs()))
        }),
    })
}

fn analizar(teclado: &Keyboard, cuentas: &Counts) -> (Option<Analysis>, f64) {
    let desde = Instant::now();
    let frecuencias = Frequencies::from_counts(cuentas);
    let hallado = analyze(teclado, &frecuencias, &Options::default()).ok();
    (hallado, desde.elapsed().as_secs_f64() * 1000.0)
}

/// `principio` es `None` al calcular el propio principio.
fn resumir(
    hallado: Option<&Analysis>,
    milisegundos: f64,
    principio: Option<&Resultados>,
) -> Resultados {
    let dedos = Finger::ALL.into_iter().enumerate().map(|(i, dedo)| Carga {
        dedo: dedo.code(),
        nombre: DEDOS[i],
        cifra: cifra(
            hallado.and_then(|h| h.finger(dedo)),
            principio.and_then(|p| p.dedos[i].cifra.as_ref()),
        ),
    });
    Resultados {
        sfb: cifra(
            hallado.and_then(|h| h.metric(Metric::Sfb)),
            principio.and_then(|p| p.sfb.as_ref()),
        ),
        alternancia: cifra(
            hallado.and_then(|h| h.metric(Metric::Alternation)),
            principio.and_then(|p| p.alternancia.as_ref()),
        ),
        cobertura: cifra(
            hallado.and_then(Analysis::coverage),
            principio.and_then(|p| p.cobertura.as_ref()),
        ),
        dedos: dedos.collect(),
        milisegundos,
    }
}

/// Un teclado con su historia.
struct Hoja {
    teclado: Keyboard,
    principio: Keyboard,
    deshechos: Vec<Keyboard>,
    rehechos: Vec<Keyboard>,
    hallado: Option<Analysis>,
    inicial: Resultados,
    resultados: Resultados,
}

impl Hoja {
    fn nueva(cual: Teclado, cuentas: &Counts) -> Self {
        let teclado = construir(cual);
        let (hallado, ms) = analizar(&teclado, cuentas);
        let inicial = resumir(hallado.as_ref(), ms, None);
        Self {
            principio: teclado.clone(),
            resultados: resumir(hallado.as_ref(), ms, Some(&inicial)),
            inicial,
            hallado,
            teclado,
            deshechos: Vec::new(),
            rehechos: Vec::new(),
        }
    }

    fn medir(&mut self, cuentas: &Counts) {
        let (hallado, ms) = analizar(&self.teclado, cuentas);
        self.resultados = resumir(hallado.as_ref(), ms, Some(&self.inicial));
        self.hallado = hallado;
    }

    fn cambiar(&mut self, nuevo: Keyboard, cuentas: &Counts) {
        if nuevo != self.teclado {
            self.deshechos
                .push(std::mem::replace(&mut self.teclado, nuevo));
            self.rehechos.clear();
            self.medir(cuentas);
        }
    }

    /// Deshace (`atras`) o rehace un paso.
    fn mover(&mut self, atras: bool, cuentas: &Counts) -> bool {
        let (de, a) = if atras {
            (&mut self.deshechos, &mut self.rehechos)
        } else {
            (&mut self.rehechos, &mut self.deshechos)
        };
        let Some(otro) = de.pop() else {
            return false;
        };
        a.push(std::mem::replace(&mut self.teclado, otro));
        self.medir(cuentas);
        true
    }
}

/// El preajuste con letras españolas, digitación tradicional y la capa
/// `Números`: 789 456 123 0 bajo la mano derecha.
fn construir(cual: Teclado) -> Keyboard {
    let (preajuste, activa) = match cual {
        Teclado::Iso => (Preset::Iso, "A06"),
        Teclado::Ergodox => (Preset::Ergodox, "LT2"),
    };
    let (mut teclado, _) = preajuste
        .build(Letters::Spanish, Fingering::Traditional)
        .expect("preajuste");
    let capa = Legend::Function(Function::Layer(NUMEROS.to_owned()));
    teclado.set_legend(activa, Some(capa)).expect("tecla libre");
    let cifras = [
        ("D07", "7"),
        ("D08", "8"),
        ("D09", "9"),
        ("C07", "4"),
        ("C08", "5"),
        ("C09", "6"),
        ("B07", "1"),
        ("B08", "2"),
        ("B09", "3"),
        ("C10", "0"),
    ];
    for (id, cifra) in cifras {
        let sitio = Slot::on(NUMEROS, Level::Plain);
        let cifra = Legend::Text(cifra.to_owned());
        teclado.set_slot(id, sitio, Some(cifra)).expect("existe");
    }
    teclado
}

fn nombre_de_funcion(funcion: &Function) -> String {
    match funcion {
        Function::Enter => "Intro".to_owned(),
        Function::Shift => "Mayús".to_owned(),
        Function::AltGr => "AltGr".to_owned(),
        Function::Caps => "Bloq Mayús".to_owned(),
        Function::Layer(capa) if capa == NUMEROS => "Números".to_owned(),
        Function::Layer(capa) if capa == "signos" => "Signos".to_owned(),
        Function::Layer(capa) => capa.clone(),
    }
}

/// Los rótulos del preajuste que vienen en inglés.
fn en_espanol(rotulo: String) -> String {
    match rotulo.as_str() {
        "Backspace" => "Retroceso".to_owned(),
        "Menu" => "Menú".to_owned(),
        _ => rotulo,
    }
}

/// Lo que se enseña en una tecla. Los rótulos y las funciones que ocupan la
/// tecla se ven en todas las capas y niveles.
fn rotulo(teclado: &Keyboard, id: &str, sitio: Slot) -> Option<(String, Clase)> {
    let fijo = match teclado.legend(id) {
        Some(Legend::Function(f)) if f.holds() => teclado.legend(id).cloned(),
        Some(Legend::Label(_)) => teclado.legend(id).cloned(),
        _ => None,
    };
    Some(match fijo.or_else(|| teclado.effective(id, sitio))? {
        Legend::Text(t) if t == " " => ("Espacio".to_owned(), Clase::Letra),
        Legend::Text(t) => (t, Clase::Letra),
        Legend::Dead(marca) => (marca.to_string(), Clase::Muerta),
        Legend::Function(f) => (nombre_de_funcion(&f), Clase::Funcion),
        Legend::Label(r) => (en_espanol(r), Clase::Rotulo),
    })
}

fn girar([x, y]: [f64; 2], [cx, cy]: [f64; 2], grados: f64) -> [f64; 2] {
    let (seno, coseno) = grados.to_radians().sin_cos();
    let (dx, dy) = (x - cx, y - cy);
    [cx + coseno * dx - seno * dy, cy + seno * dx + coseno * dy]
}

fn esquinas([x, y, w, h]: [f64; 4]) -> [[f64; 2]; 4] {
    [[x, y], [x + w, y], [x, y + h], [x + w, y + h]]
}

/// La caja que contiene unos puntos.
fn caja(puntos: impl Iterator<Item = [f64; 2]>) -> [f64; 4] {
    let vacia = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    puntos.fold(vacia, |c, [x, y]| {
        [c[0].min(x), c[1].min(y), c[2].max(x), c[3].max(y)]
    })
}

pub struct Mesa {
    cuentas: Counts,
    iso: Hoja,
    ergodox: Hoja,
    teclado: Teclado,
    capa: Capa,
    nivel: Nivel,
}

impl Default for Mesa {
    fn default() -> Self {
        Self::nueva()
    }
}

impl Mesa {
    pub fn nueva() -> Self {
        let cuentas = contar();
        Self {
            iso: Hoja::nueva(Teclado::Iso, &cuentas),
            ergodox: Hoja::nueva(Teclado::Ergodox, &cuentas),
            cuentas,
            teclado: Teclado::Iso,
            capa: Capa::Base,
            nivel: Nivel::Normal,
        }
    }

    fn hoja(&self) -> &Hoja {
        match self.teclado {
            Teclado::Iso => &self.iso,
            Teclado::Ergodox => &self.ergodox,
        }
    }

    /// La hoja a la vista y las cuentas, para cambiarla.
    fn hoja_mut(&mut self) -> (&mut Hoja, &Counts) {
        let hoja = match self.teclado {
            Teclado::Iso => &mut self.iso,
            Teclado::Ergodox => &mut self.ergodox,
        };
        (hoja, &self.cuentas)
    }

    /// Cada teclado guarda sus cambios al pasar al otro.
    pub fn elegir_teclado(&mut self, teclado: Teclado) {
        self.teclado = teclado;
    }

    pub fn elegir_capa(&mut self, capa: Capa) {
        self.capa = capa;
    }

    pub fn elegir_nivel(&mut self, nivel: Nivel) {
        self.nivel = nivel;
    }

    /// Todo lo que hay que dibujar, con cada mitad girada `giro` grados hacia
    /// dentro (en ISO, el teclado entero).
    pub fn vista(&self, giro: f64) -> Vista {
        let hoja = self.hoja();
        let teclado = &hoja.teclado;
        let giro = giro.clamp(0.0, GIRO_MAXIMO);
        let partido = teclado.geometry().split == Some(true);
        let [x0, _, x1, _] = teclado.bounds(1.0);
        let centro = (x0 + x1) / 2.0;
        let grupo_de = |x: f64| usize::from(partido && x > centro);
        let sitio = Slot {
            layer: (self.capa == Capa::Numeros).then_some(NUMEROS),
            level: self.nivel.de_zka(),
        };
        let cargas: Vec<Option<f64>> = teclado
            .keys()
            .iter()
            .map(|t| {
                let parte = hoja.hallado.as_ref()?.key_share(&t.id)?;
                Some(parte.ratio()? * 100.0)
            })
            .collect();
        let mayor = cargas.iter().flatten().fold(0.0_f64, |m, c| m.max(*c));
        let teclas: Vec<Tecla> = teclado
            .keys()
            .iter()
            .zip(&cargas)
            .map(|(t, &carga)| {
                let (texto, clase) = rotulo(teclado, &t.id, sitio).unzip();
                Tecla {
                    id: t.id.clone(),
                    x: t.x,
                    y: t.y,
                    w: t.w,
                    h: t.h,
                    extra: t.extra,
                    giro: t.angle,
                    grupo: grupo_de(t.x),
                    texto,
                    clase,
                    dedo: teclado.finger(&t.id).map(Finger::code),
                    carga,
                    carga_texto: carga.map(|c| format!("{} %", decimal(c))),
                    intensidad: carga.filter(|_| mayor > 0.0).map_or(0.0, |c| c / mayor),
                }
            })
            .collect();
        // Los puntos de las teclas de cada grupo, sin girar la mitad.
        let puntos = |grupo: usize| {
            let suyas = teclado
                .keys()
                .iter()
                .filter(move |t| grupo_de(t.x) == grupo);
            suyas.flat_map(|t| {
                t.rectangles(1.0)
                    .into_iter()
                    .flat_map(esquinas)
                    .map(move |p| girar(p, [t.x, t.y], t.angle))
            })
        };
        let grupos: Vec<Grupo> = (0..if partido { 2 } else { 1 })
            .map(|g| {
                let [a, b, c, d] = caja(puntos(g));
                Grupo {
                    pivote: [(a + c) / 2.0, (b + d) / 2.0],
                    angulo: if g == 0 { giro } else { -giro },
                }
            })
            .collect();
        let limites =
            caja(grupos.iter().enumerate().flat_map(|(g, grupo)| {
                puntos(g).map(move |p| girar(p, grupo.pivote, grupo.angulo))
            }));
        Vista {
            teclado: self.teclado,
            capa: self.capa,
            nivel: self.nivel,
            teclas,
            grupos,
            limites,
            puede_deshacer: !hoja.deshechos.is_empty(),
            puede_rehacer: !hoja.rehechos.is_empty(),
        }
    }

    /// Intercambia los cuatro niveles de la capa a la vista.
    pub fn intercambiar(&mut self, a: &str, b: &str) -> Result<(), String> {
        let capa = (self.capa == Capa::Numeros).then_some(NUMEROS);
        let (hoja, cuentas) = self.hoja_mut();
        let mut nuevo = hoja.teclado.clone();
        nuevo.swap_layer(a, b, capa).map_err(|_| {
            "Ese cambio no vale: una tecla de función, como Mayús, ocupa la tecla entera."
                .to_owned()
        })?;
        hoja.cambiar(nuevo, cuentas);
        Ok(())
    }

    pub fn resultados(&self) -> &Resultados {
        &self.hoja().resultados
    }

    pub fn deshacer(&mut self) -> bool {
        let (hoja, cuentas) = self.hoja_mut();
        hoja.mover(true, cuentas)
    }

    pub fn rehacer(&mut self) -> bool {
        let (hoja, cuentas) = self.hoja_mut();
        hoja.mover(false, cuentas)
    }

    /// Vuelve al principio. Es un cambio más: se puede deshacer.
    pub fn reiniciar(&mut self) {
        let (hoja, cuentas) = self.hoja_mut();
        hoja.cambiar(hoja.principio.clone(), cuentas);
    }

    /// El teclado a la vista, para analizarlo con `zka`.
    pub fn teclado_json(&self) -> String {
        self.hoja().teclado.to_json()
    }
}
