//! Dos objetivos: sus porcentajes y la diferencia B−A.

use std::cmp::Ordering;

use crate::presentation::number::Value;
use crate::statistics::Pattern;

use super::query::Query;
use super::source::{Distribution, Raw, Source};

/// B−A: cuánto y hacia dónde.
#[derive(Debug, Clone, Copy)]
pub struct Difference {
    /// El tamaño, sin signo.
    pub size: Value,
    /// B es menor que A.
    pub negative: bool,
    /// Los dos lados eran exactos y la resta no: no cabe en 128 bits.
    pub approximate: bool,
}

/// Un patrón en A y en B; `None` donde no hay ventanas.
pub type Row = [Option<Raw>; 2];

/// Las cifras de una [`Row`].
#[derive(Debug, Clone, Copy)]
pub struct Shares {
    /// El porcentaje en A.
    pub a: Option<Value>,
    /// El porcentaje en B.
    pub b: Option<Value>,
    /// B−A, si se saben los dos.
    pub difference: Option<Difference>,
}

/// Las cuotas de una fila en A y en B y su diferencia.
pub fn shares(a: &Distribution, b: &Distribution, row: &Row) -> Shares {
    let [first, second] = *row;
    let (first, second) = (first.map(|r| a.stat(r)), second.map(|r| b.stat(r)));
    let fractions = first.and_then(|s| a.fraction(s));
    let fractions = fractions.zip(second.and_then(|s| b.fraction(s)));
    let (first, second) = (first.and_then(|s| s.share), second.and_then(|s| s.share));
    let difference = first.zip(second).map(|(a, b)| difference(a, b, fractions));
    Shares {
        a: first,
        b: second,
        difference,
    }
}

/// Las reglas de todo lo que interviene en los dos son las mismas.
pub fn same_rules(a: &Source, b: &Source) -> bool {
    let rules = a.rules().into_iter().chain(b.rules()).collect::<Vec<_>>();
    !rules.windows(2).any(|pair| pair[0] != pair[1])
}

impl Query {
    /// La unión de los patrones que cumplen los filtros, en orden: por valor es
    /// por el tamaño de la diferencia.
    pub fn compared<'a>(
        &'a self,
        a: &'a Distribution,
        b: &'a Distribution,
    ) -> Vec<(&'a Pattern, Row)> {
        // Ausente donde hay ventanas es cero; sin ventanas, desconocido.
        let row = |pattern: &'a Pattern| {
            let found = |side: &Distribution| side.get(pattern).or(side.zero);
            (pattern, [found(a), found(b)])
        };
        let mut rows: Vec<(&Pattern, Row)> = match &self.pattern {
            // Sin ventanas en ninguno no hay nada que mostrar.
            Some(wanted) => (a.zero.is_some() || b.zero.is_some())
                .then(|| row(wanted))
                .into_iter()
                .collect(),
            None => {
                let only_b = b.iter().filter(|(pattern, _)| a.get(pattern).is_none());
                let all = a.iter().chain(only_b);
                all.map(|(pattern, _)| row(pattern)).collect()
            }
        };
        rows.retain(|(pattern, _)| self.accepts(pattern));
        self.sort(&mut rows, |one, other| {
            match (shares(a, b, one).difference, shares(a, b, other).difference) {
                (Some(one), Some(other)) => by_size(&one.size, &other.size),
                (one, other) => one.is_some().cmp(&other.is_some()),
            }
        });
        // Sin diferencia van al final en los dos sentidos; el resto no se mueve.
        if !self.by_pattern {
            rows.sort_by_key(|(_, row)| shares(a, b, row).difference.is_none());
        }
        rows
    }
}

/// Las diferencias exactas se comparan como son; las de mezcla, redondeadas a
/// 1e-14.
pub(super) fn by_size(one: &Value, other: &Value) -> Ordering {
    match (*one, *other) {
        (Value::Float(one), Value::Float(other)) => {
            (one * 1e14).round().total_cmp(&(other * 1e14).round())
        }
        (Value::Exact(one, _), Value::Exact(other, _)) => one.cmp(&other),
        _ => one.approximate().total_cmp(&other.approximate()),
    }
}

/// Con dos cocientes de enteros, B−A = (C_B·T_A − C_A·T_B) / (T_A·T_B). Entre
/// conteos cabe siempre en 128 bits; con los decimales de un porcentaje, puede
/// que no. Ninguna cuota pasa de 1, así que si cabe T_A·T_B cabe todo.
fn difference(a: Value, b: Value, fractions: Option<((u128, u128), (u128, u128))>) -> Difference {
    let exact = |size, negative| Difference {
        size,
        negative,
        approximate: false,
    };
    // Sobre el mismo total, como dos tablas de porcentajes, se restan.
    if let (Value::Exact(a, whole), Value::Exact(b, other)) = (a, b) {
        if whole == other {
            return exact(Value::Exact(a.abs_diff(b), whole), b < a);
        }
    }
    let product = fractions.and_then(|((_, a), (_, b))| a.checked_mul(b));
    if let Some((((a, of_a), (b, of_b)), whole)) = fractions.zip(product) {
        let (a, b) = (a * of_b, b * of_a);
        return exact(Value::Exact(a.abs_diff(b), whole), b < a);
    }
    let (a, b) = (a.approximate(), b.approximate());
    let mut difference = b - a;
    // Lo que no se distingue del ruido de las tasas es cero.
    if difference.abs() <= 1e-13 * a.max(b) {
        difference = 0.0;
    }
    Difference {
        size: Value::Float(difference.abs()),
        negative: difference < 0.0,
        approximate: fractions.is_some(),
    }
}
