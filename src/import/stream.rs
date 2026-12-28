//! Tubería de caracteres y grafemas, y el estado que comparten sus etapas.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

use unicode_normalization::char::{canonical_combining_class, decompose_canonical};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

use super::{ImportError, Invisible, Replaced};
use crate::corpus::{unify_line_endings, Action, Profile};

/// Un texto nunca ocupa más de ocho veces lo que ocupa normalizado: cada carácter
/// canónico viene como mucho de 4 bytes, y uno compuesto (2 bytes o más) reúne
/// como mucho cuatro.
const MAX_SHRINKAGE: usize = 8;

/// Avisos de un documento.
pub(super) struct Report {
    pub(super) replaced: Option<Replaced>,
    pub(super) invisible: Invisible,
    pub(super) composition_changed: bool,
}

/// Estado compartido por las etapas de una importación. Las etapas son iteradores
/// que terminan antes de tiempo si hay un fallo; el primero queda registrado aquí.
pub(super) struct Monitor {
    max_text_bytes: usize,
    pub(super) max_grapheme_bytes: usize,
    failure: RefCell<Option<ImportError>>,
    replaced: Cell<Option<Replaced>>,
    invisible: RefCell<Invisible>,
    line_endings_changed: Cell<bool>,
    composition_changed: Cell<bool>,
    /// Caracteres que entraron en NFC y aún no salieron: los que él retiene.
    unmatched: RefCell<VecDeque<char>>,
}

impl Monitor {
    pub(super) fn new(max_text_bytes: usize, max_grapheme_bytes: usize) -> Self {
        Self {
            max_text_bytes,
            max_grapheme_bytes,
            failure: RefCell::new(None),
            replaced: Cell::new(None),
            invisible: RefCell::default(),
            line_endings_changed: Cell::new(false),
            composition_changed: Cell::new(false),
            unmatched: RefCell::default(),
        }
    }

    pub(super) fn fail(&self, error: ImportError) {
        self.failure.borrow_mut().get_or_insert(error);
    }

    pub(super) fn failed(&self) -> bool {
        self.failure.borrow().is_some()
    }

    pub(super) fn note_replacement(&self, offset: u64) {
        let (previous, first_offset) = match self.replaced.get() {
            Some(replaced) => (replaced.count, replaced.first_offset),
            None => (0, offset),
        };
        let Some(count) = previous.checked_add(1) else {
            return self.fail(ImportError::CountOverflow);
        };
        self.replaced.set(Some(Replaced {
            count,
            first_offset,
        }));
    }

    /// Alguna fuente traía un CR.
    pub(super) fn line_endings_changed(&self) -> bool {
        self.line_endings_changed.get()
    }

    /// NFC cambió algún texto.
    pub(super) fn composition_changed(&self) -> bool {
        self.composition_changed.get()
    }

    /// El primer fallo o, si no lo hubo, los avisos acumulados desde la llamada
    /// anterior, que se olvidan.
    pub(super) fn take_report(&self) -> Result<Report, ImportError> {
        if let Some(error) = self.failure.borrow_mut().take() {
            return Err(error);
        }
        self.unmatched.borrow_mut().clear();
        Ok(Report {
            replaced: self.replaced.take(),
            invisible: self.invisible.take(),
            composition_changed: self.composition_changed.replace(false),
        })
    }

    /// Termina la importación: el primer fallo, o los avisos si no lo hubo.
    pub(super) fn finish(self) -> Result<(Option<Replaced>, Invisible), ImportError> {
        match self.failure.into_inner() {
            Some(error) => Err(error),
            None => Ok((self.replaced.get(), self.invisible.into_inner())),
        }
    }

    /// Texto en normalización base, limitado a `max_text_bytes`.
    pub(super) fn base_text<'a>(
        &'a self,
        chars: impl Iterator<Item = char> + 'a,
    ) -> impl Iterator<Item = char> + 'a {
        let mut length = 0;
        let chars = self.bounded_marks(chars).inspect(|&c| {
            if c == '\r' {
                self.line_endings_changed.set(true);
            }
        });
        // NFC no quita caracteres sin cambiar uno anterior, así que basta con
        // comparar lo que sale con lo que entró, en orden, hasta la primera diferencia.
        let entering = unify_line_endings(chars).inspect(|&c| {
            if !self.composition_changed.get() {
                self.unmatched.borrow_mut().push_back(c);
            }
        });
        let leaving = entering.nfc().inspect(|&c| {
            if !self.composition_changed.get() {
                let mut unmatched = self.unmatched.borrow_mut();
                if unmatched.pop_front() != Some(c) {
                    self.composition_changed.set(true);
                    unmatched.clear();
                }
            }
        });
        leaving.map_while(move |c| {
            length += c.len_utf8();
            if length > self.max_text_bytes {
                self.fail(ImportError::TooLarge {
                    max_text_bytes: self.max_text_bytes,
                });
                return None;
            }
            if is_invisible(c) {
                let mut invisible = self.invisible.borrow_mut();
                let count = invisible.entry(c).or_default();
                let Some(next) = count.checked_add(1) else {
                    self.fail(ImportError::CountOverflow);
                    return None;
                };
                *count = next;
            }
            Some(c)
        })
    }

    /// Limita las marcas combinantes seguidas, que NFC debe retener para ordenarlas.
    pub(super) fn bounded_marks<'a>(
        &'a self,
        chars: impl Iterator<Item = char> + 'a,
    ) -> impl Iterator<Item = char> + 'a {
        let mut marks = 0;
        chars.map_while(move |c| {
            marks = match starts_with_mark(c) {
                false => 0,
                true => marks + c.len_utf8(),
            };
            if marks > self.max_grapheme_bytes.saturating_mul(MAX_SHRINKAGE) {
                self.fail(ImportError::GraphemeTooLong {
                    max_grapheme_bytes: self.max_grapheme_bytes,
                });
                return None;
            }
            Some(c)
        })
    }
}

/// NFC retiene todo carácter cuya descomposición canónica empieza por una marca,
/// aunque su propia clase combinante sea 0 (U+0F73).
fn starts_with_mark(c: char) -> bool {
    let mut first = None;
    decompose_canonical(c, |part| {
        first.get_or_insert(part);
    });
    first.is_some_and(|part| canonical_combining_class(part) != 0)
}

/// Caracteres de un tramo tras una única pasada de reglas.
pub(super) struct Survivors<'a, G> {
    pub(super) graphemes: &'a mut G,
    pub(super) profile: &'a Profile,
    pub(super) current: std::vec::IntoIter<char>,
    /// Se agotó el documento, no solo el tramo.
    pub(super) finished: &'a mut bool,
    pub(super) run_ended: bool,
}

impl<G: Iterator<Item = String>> Iterator for Survivors<'_, G> {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        loop {
            if let Some(c) = self.current.next() {
                return Some(c);
            }
            if self.run_ended {
                return None;
            }
            match self.graphemes.next() {
                None => {
                    *self.finished = true;
                    self.run_ended = true;
                }
                Some(grapheme) => match self.profile.action_for(&grapheme) {
                    Action::Preserve => {
                        self.current = grapheme.chars().collect::<Vec<_>>().into_iter();
                    }
                    Action::Remove => {}
                    Action::Boundary => self.run_ended = true,
                },
            }
        }
    }
}

/// Grafemas extendidos de un flujo de caracteres.
///
/// Una frontera ya encontrada es definitiva: las reglas de UAX #29 solo miran el
/// carácter siguiente, y hacia atrás nunca más allá del inicio del grafema. Por
/// eso basta con retener el último grafema del búfer, que aún puede crecer.
pub(super) struct Graphemes<'a, I> {
    chars: I,
    monitor: &'a Monitor,
    buffer: String,
    ready: std::vec::IntoIter<String>,
    ended: bool,
}

impl<'a, I: Iterator<Item = char>> Graphemes<'a, I> {
    const BUFFER: usize = 4096;

    pub(super) fn new(chars: I, monitor: &'a Monitor) -> Self {
        Self {
            chars,
            monitor,
            buffer: String::new(),
            ready: Vec::new().into_iter(),
            ended: false,
        }
    }

    fn refill(&mut self) {
        // Duplicar evita volver a recorrer muchas veces un grafema muy largo.
        let target = Self::BUFFER.max(self.buffer.len() * 2);
        while self.buffer.len() < target {
            match self.chars.next() {
                Some(c) => self.buffer.push(c),
                None => {
                    self.ended = true;
                    break;
                }
            }
        }
        let mut clusters: Vec<String> = self.buffer.graphemes(true).map(str::to_owned).collect();
        self.buffer.clear();
        if !self.ended {
            self.buffer = clusters.pop().unwrap_or_default();
            if self.buffer.len() > self.monitor.max_grapheme_bytes {
                clusters.push(std::mem::take(&mut self.buffer));
                self.ended = true;
            }
        }
        self.ready = clusters.into_iter();
    }
}

impl<I: Iterator<Item = char>> Iterator for Graphemes<'_, I> {
    type Item = String;

    fn next(&mut self) -> Option<String> {
        loop {
            if let Some(grapheme) = self.ready.next() {
                if grapheme.len() > self.monitor.max_grapheme_bytes {
                    self.monitor.fail(ImportError::GraphemeTooLong {
                        max_grapheme_bytes: self.monitor.max_grapheme_bytes,
                    });
                    self.ended = true;
                    self.ready = Vec::new().into_iter();
                    return None;
                }
                return Some(grapheme);
            }
            if self.ended {
                return None;
            }
            self.refill();
        }
    }
}

/// Controles (salvo tabulación y LF), formatos sin trazo, selectores de variación
/// y espacios distintos de U+0020. Es el criterio de los avisos de invisibles.
pub fn is_invisible(c: char) -> bool {
    match c {
        '\t' | '\n' => false,
        '\u{a0}' | '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}'..='\u{1160}' => true,
        '\u{1680}' | '\u{17b4}'..='\u{17b5}' | '\u{180b}'..='\u{180f}' => true,
        '\u{2000}'..='\u{200f}' | '\u{2028}'..='\u{202f}' | '\u{205f}'..='\u{206f}' => true,
        '\u{3000}' | '\u{3164}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' => true,
        '\u{fff0}'..='\u{fffb}' | '\u{1bca0}'..='\u{1bca3}' => true,
        '\u{1d173}'..='\u{1d17a}' | '\u{e0000}'..='\u{e0fff}' => true,
        '\u{2800}' | '\u{13430}'..='\u{1343f}' => true,
        _ => c.is_control(),
    }
}

#[cfg(test)]
mod tests {
    //! Extremos aritméticos que ningún archivo real puede alcanzar.
    use super::*;

    #[test]
    fn warning_counters_fail_without_wrapping() {
        let replacements = Monitor::new(usize::MAX, usize::MAX);
        replacements.replaced.set(Some(Replaced {
            count: u64::MAX,
            first_offset: 0,
        }));
        replacements.note_replacement(1);
        let outcome = replacements.finish();
        assert!(matches!(outcome, Err(ImportError::CountOverflow)));

        let invisible = Monitor::new(usize::MAX, usize::MAX);
        invisible.invisible.borrow_mut().insert('\0', u64::MAX);
        invisible.base_text(std::iter::once('\0')).for_each(drop);
        let outcome = invisible.finish();
        assert!(matches!(outcome, Err(ImportError::CountOverflow)));
    }
}
