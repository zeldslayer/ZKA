//! Teclados (U10): forma, dedos, reposos y letras. Su contrato está en
//! `docs/ENCARGO-U10.md`.
//!
//! La unidad es `u`, una tecla normal; `y` crece hacia abajo y los ángulos, en
//! grados, son positivos en el sentido del reloj. Un [`Keyboard`] solo se
//! obtiene comprobado, y sus cambios no rompen sus invariantes.

use std::collections::HashSet;

/// Los límites del modelo.
const MOST_KEYS: usize = 1000;
const FARTHEST: f64 = 1000.0;
const LARGEST: f64 = 100.0;
const WIDEST_ANGLE: f64 = 360.0;

/// Una tecla. `x` e `y` son su centro, y gira sobre él.
#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    /// `[A-Z][A-Z0-9]{1,7}`, único en el teclado.
    pub id: String,
    /// Centro.
    pub x: f64,
    /// Centro, hacia abajo.
    pub y: f64,
    /// Ancho.
    pub w: f64,
    /// Alto.
    pub h: f64,
    /// Giro sobre su centro.
    pub angle: f64,
    /// Segundo rectángulo `[x, y, ancho, alto]`, desde la esquina superior
    /// izquierda del primero, como en KLE. Solo para dibujar.
    pub extra: Option<[f64; 4]>,
    /// Los dos pulgares pueden reposar en ella.
    pub shared_thumb: bool,
}

/// Hacia dónde se escalonan las teclas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stagger {
    /// Por filas, como en una máquina de escribir.
    Row,
    /// Por columnas.
    Column,
    /// Cuadrícula.
    None,
}

/// La forma física.
#[derive(Debug, Clone, PartialEq)]
pub struct Geometry {
    /// `None` si no se sabe.
    pub stagger: Option<Stagger>,
    /// Si las manos van separadas; `None` si no se sabe.
    pub split: Option<bool>,
    /// Ángulo de la mano izquierda.
    pub left_angle: f64,
    /// Ángulo de la mano derecha.
    pub right_angle: f64,
    /// En el orden en que se guardan.
    pub keys: Vec<Key>,
}

/// Qué invariante no se cumple.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyboardError {
    /// El nombre no tiene de 1 a 200 caracteres sin controles.
    Name,
    /// No hay de 1 a 1000 teclas.
    KeyCount(usize),
    /// Un id que no tiene la forma pedida.
    Id(String),
    /// Dos teclas con el mismo id.
    RepeatedId(String),
    /// Un número de una tecla que no es finito o se sale de sus límites.
    Number {
        /// La tecla.
        id: String,
        /// `x`, `y`, `w`, `h`, `angle` o `extra`.
        field: &'static str,
    },
    /// El ángulo de una mano no es finito o pasa de 360.
    HandAngle,
}

/// Un teclado que cumple sus invariantes.
#[derive(Debug, Clone, PartialEq)]
pub struct Keyboard {
    name: String,
    geometry: Geometry,
}

impl Keyboard {
    /// Un teclado sin dedos ni letras.
    pub fn new(name: &str, geometry: Geometry) -> Result<Self, KeyboardError> {
        check_name(name)?;
        let count = geometry.keys.len();
        if !(1..=MOST_KEYS).contains(&count) {
            return Err(KeyboardError::KeyCount(count));
        }
        let mut ids = HashSet::new();
        for key in &geometry.keys {
            check_key(key)?;
            if !ids.insert(key.id.as_str()) {
                return Err(KeyboardError::RepeatedId(key.id.clone()));
            }
        }
        if ![geometry.left_angle, geometry.right_angle]
            .into_iter()
            .all(angle)
        {
            return Err(KeyboardError::HandAngle);
        }
        Ok(Self {
            name: name.to_owned(),
            geometry,
        })
    }

    /// El nombre.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// La forma.
    pub fn geometry(&self) -> &Geometry {
        &self.geometry
    }

    /// Las teclas, en su orden.
    pub fn keys(&self) -> &[Key] {
        &self.geometry.keys
    }
}

fn check_name(name: &str) -> Result<(), KeyboardError> {
    let length = name.chars().count();
    if !(1..=200).contains(&length) || name.chars().any(char::is_control) {
        return Err(KeyboardError::Name);
    }
    Ok(())
}

fn angle(angle: f64) -> bool {
    // NaN no cumple ninguna comparación.
    angle.abs() <= WIDEST_ANGLE
}

fn check_key(key: &Key) -> Result<(), KeyboardError> {
    let id = key.id.as_bytes();
    let formed = (2..=8).contains(&id.len())
        && id[0].is_ascii_uppercase()
        && id
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
    if !formed {
        return Err(KeyboardError::Id(key.id.clone()));
    }
    let place = |value: f64| value.abs() <= FARTHEST;
    let size = |value: f64| value > 0.0 && value <= LARGEST;
    let checks = [
        (place(key.x), "x"),
        (place(key.y), "y"),
        (size(key.w), "w"),
        (size(key.h), "h"),
        (angle(key.angle), "angle"),
        (
            key.extra
                .is_none_or(|[x, y, w, h]| place(x) && place(y) && size(w) && size(h)),
            "extra",
        ),
    ];
    match checks.into_iter().find(|check| !check.0) {
        None => Ok(()),
        Some((_, field)) => Err(KeyboardError::Number {
            id: key.id.clone(),
            field,
        }),
    }
}
