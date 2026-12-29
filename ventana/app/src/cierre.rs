//! Pedir cerrar: decide Rust con lo que la página le conteste, con plazo. Una
//! página colgada o muerta no puede dejar la ventana sin cerrar.

use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

use crate::textos;

/// Lo que se pregunta sin la página, según lo que hay en juego.
pub fn question(dirty: bool, importing: bool) -> &'static str {
    match (dirty, importing) {
        (false, false) => textos::NOT_ANSWERING,
        (true, false) => textos::NOT_ANSWERING_WITH_CHANGES,
        (false, true) => textos::NOT_ANSWERING_IMPORTING,
        (true, true) => textos::NOT_ANSWERING_BOTH,
    }
}

#[derive(Default)]
pub struct Closing {
    state: Mutex<State>,
    answered: Condvar,
}

#[derive(Default)]
struct State {
    asked: u64,
    answer: u64,
    busy: bool,
}

impl Closing {
    /// El número de una petición nueva; `None` si ya hay una en curso.
    pub fn request(&self) -> Option<u64> {
        let mut state = self.lock();
        if state.busy {
            return None;
        }
        state.busy = true;
        state.asked += 1;
        Some(state.asked)
    }

    /// La página contesta que se hace cargo de la petición `id`.
    pub fn answer(&self, id: u64) {
        let mut state = self.lock();
        state.answer = id;
        self.answered.notify_all();
    }

    /// Verdadero si la página contesta a tiempo. Si no, la petición sigue en
    /// curso, con quien espera, hasta [`Closing::release`].
    pub fn wait(&self, id: u64, deadline: Duration) -> bool {
        let waited = self
            .answered
            .wait_timeout_while(self.lock(), deadline, |state| state.answer != id);
        let (mut state, _) = waited.unwrap_or_else(|it| it.into_inner());
        let answered = state.answer == id;
        if answered {
            state.busy = false;
        }
        answered
    }

    pub fn release(&self) {
        self.lock().busy = false;
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|it| it.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    const SOON: Duration = Duration::from_millis(50);

    #[test]
    fn without_the_page_the_question_says_what_is_at_stake() {
        assert_eq!(question(false, false), textos::NOT_ANSWERING);
        assert_eq!(question(true, false), textos::NOT_ANSWERING_WITH_CHANGES);
        let importing = question(false, true);
        assert!(importing.contains("importación") && importing.contains("cancela"));
        let both = question(true, true);
        assert!(both.contains("importación") && both.contains("recuperación"));
    }

    #[test]
    fn a_page_that_does_not_answer_is_given_up_after_the_deadline() {
        let closing = Closing::default();
        let id = closing.request().unwrap();
        let start = Instant::now();
        assert!(!closing.wait(id, SOON));
        assert!(start.elapsed() >= SOON);
    }

    #[test]
    fn a_page_that_answers_takes_charge() {
        let closing = Closing::default();
        let id = closing.request().unwrap();
        std::thread::scope(|scope| {
            scope.spawn(|| closing.answer(id));
            assert!(closing.wait(id, Duration::from_secs(10)));
        });
        // La siguiente vez se le vuelve a preguntar, y la contestación vieja no vale.
        let next = closing.request().unwrap();
        closing.answer(id);
        assert!(!closing.wait(next, SOON));
    }

    #[test]
    fn while_a_request_is_pending_there_is_no_second_one() {
        let closing = Closing::default();
        let id = closing.request().unwrap();
        assert!(closing.request().is_none());
        assert!(!closing.wait(id, SOON));
        // El diálogo del sistema sigue a la vista.
        assert!(closing.request().is_none());
        closing.release();
        assert!(closing.request().is_some());
    }
}
