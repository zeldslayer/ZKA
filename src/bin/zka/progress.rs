//! Los MB leídos, para que una lectura larga no parezca detenida.

use std::cell::{Cell, RefCell};
use std::io::{self, IsTerminal, Read, Write};
use std::time::{Duration, Instant};

use crate::text::Lang;

/// Lleva la cuenta de lo leído y la escribe como mucho una vez por intervalo.
pub struct Meter<W> {
    out: RefCell<W>,
    enabled: bool,
    interval: Duration,
    lang: Lang,
    /// En medios bytes: un archivo entero se lee dos veces.
    halves: Cell<u64>,
    last: Cell<Instant>,
    shown: Cell<bool>,
}

impl Meter<io::Stderr> {
    /// En el canal de errores, solo si es una terminal, cada segundo.
    pub fn on_stderr(lang: Lang) -> Self {
        let out = io::stderr();
        let terminal = out.is_terminal();
        Self::new(out, terminal, Duration::from_secs(1), lang)
    }
}

impl<W: Write> Meter<W> {
    pub fn new(out: W, enabled: bool, interval: Duration, lang: Lang) -> Self {
        Self {
            out: RefCell::new(out),
            enabled,
            interval,
            lang,
            halves: Cell::new(0),
            last: Cell::new(Instant::now()),
            shown: Cell::new(false),
        }
    }

    /// Cuenta lo que se lea de `source`. `weight` es 1 si se va a leer dos
    /// veces y 2 si una.
    pub fn reader<R: Read>(&self, source: R, weight: u64) -> Metered<'_, R, W> {
        Metered {
            source,
            meter: self,
            weight,
        }
    }

    /// Cierra la línea que se estuviera reescribiendo.
    pub fn end(&self) {
        if self.shown.take() {
            let _ = writeln!(self.out.borrow_mut());
        }
    }

    #[cfg(test)]
    fn finish(self) -> W {
        self.end();
        self.out.into_inner()
    }

    fn count(&self, halves: u64) {
        self.halves.set(self.halves.get().saturating_add(halves));
        if !self.enabled || self.last.get().elapsed() < self.interval {
            return;
        }
        let megabytes = self.halves.get() / 2_000_000;
        let read = self.lang.pick("leídos", "read");
        let mut out = self.out.borrow_mut();
        // Si no se puede escribir, la lectura sigue igual.
        let _ = write!(out, "\r{megabytes} MB {read}").and_then(|()| out.flush());
        self.last.set(Instant::now());
        self.shown.set(true);
    }
}

pub struct Metered<'a, R, W> {
    source: R,
    meter: &'a Meter<W>,
    weight: u64,
}

impl<R: Read, W: Write> Read for Metered<'_, R, W> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let read = self.source.read(buffer)?;
        self.meter.count((read as u64).saturating_mul(self.weight));
        Ok(read)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;
    use std::time::Duration;

    use super::*;

    fn read_twice(interval: Duration, enabled: bool, weight: u64) -> String {
        let meter = Meter::new(Vec::new(), enabled, interval, Lang::Es);
        let data = vec![0; 3_000_000];
        for _ in 0..2 {
            let mut all = Vec::new();
            meter
                .reader(&data[..], weight)
                .read_to_end(&mut all)
                .unwrap();
            assert_eq!(all, data);
        }
        String::from_utf8(meter.finish()).unwrap()
    }

    #[test]
    fn megabytes_are_shown_no_more_often_than_the_interval() {
        // Un archivo entero se lee dos veces: cada pasada cuenta la mitad.
        let shown = read_twice(Duration::ZERO, true, 1);
        assert!(
            shown.starts_with('\r') && shown.ends_with("\r3 MB leídos\n"),
            "{shown:?}"
        );
        let shown = read_twice(Duration::ZERO, true, 2);
        assert!(shown.ends_with("\r6 MB leídos\n"), "{shown:?}");
        assert_eq!(read_twice(Duration::from_secs(3600), true, 1), "");
        assert_eq!(read_twice(Duration::ZERO, false, 1), "");
    }
}
