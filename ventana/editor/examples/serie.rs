//! La sesión por la entrada estándar, para compararla con `zka`: una orden por
//! línea en JSON y una línea de respuesta, `{"ok":…}` o `{"error":…}`.
//!
//! `cargo run --example serie -- [CARPETA] < ordenes.jsonl`
//!
//! `results`, `view` y `key` esperan antes a que termine todo lo pedido; las
//! secciones solo se piden con `{"show_all":true}`.

use std::io::{self, BufRead, Write};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::{json, to_value, Value};
use zka_editor::{Edit, Export, Level, Options, Origin, Problem, Session, Target};

#[derive(Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Order {
    Open(Origin),
    Edit(Edit),
    Undo,
    Redo,
    Close,
    Project(PathBuf),
    CloseProject,
    Choose(Option<Target>),
    Options(Options),
    ShowAll(bool),
    Results,
    View {
        #[serde(default)]
        layer: Option<String>,
        #[serde(default)]
        level: Option<String>,
    },
    Key {
        id: String,
        #[serde(default)]
        layer: Option<String>,
    },
    Save {
        #[serde(default)]
        over_changes: bool,
    },
    SaveAs {
        path: PathBuf,
        #[serde(default)]
        overwrite: bool,
    },
    Export {
        path: PathBuf,
        what: Export,
        #[serde(default)]
        overwrite: bool,
    },
    Recent,
    ForgetRecent,
    Recovery,
    Recover(String),
    DiscardRecovery(String),
}

fn value(found: impl Serialize) -> Result<Value, String> {
    to_value(found).map_err(|error| error.to_string())
}

fn run(session: &mut Session, order: Order) -> Result<Result<Value, Problem>, String> {
    let done = |()| Value::Null;
    Ok(match order {
        Order::Open(origin) => session.open(origin).map(|notices| json!(notices)),
        Order::Edit(edit) => session.edit(edit).map(done),
        Order::Undo => Ok(json!(session.undo())),
        Order::Redo => Ok(json!(session.redo())),
        Order::Close => {
            session.close();
            Ok(Value::Null)
        }
        Order::Project(path) => match session.open_project(path) {
            Ok(targets) => Ok(value(targets)?),
            Err(problem) => Err(problem),
        },
        Order::CloseProject => {
            session.close_project();
            Ok(Value::Null)
        }
        Order::Choose(target) => {
            session.choose(target);
            Ok(Value::Null)
        }
        Order::Options(options) => {
            session.set_options(options);
            Ok(Value::Null)
        }
        Order::ShowAll(show_all) => {
            session.show_all(show_all);
            Ok(Value::Null)
        }
        Order::Results => {
            session.wait();
            Ok(value(session.results())?)
        }
        Order::View { layer, level } => {
            let level = level.as_deref().unwrap_or("plain");
            let level = Level::from_name(level).ok_or("nivel desconocido")?;
            session.wait();
            Ok(value(session.view(layer.as_deref(), level))?)
        }
        Order::Key { id, layer } => {
            session.wait();
            match session.key(&id, layer.as_deref()) {
                Ok(detail) => Ok(value(detail)?),
                Err(problem) => Err(problem),
            }
        }
        Order::Save { over_changes } => session.save(over_changes).map(done),
        Order::SaveAs { path, overwrite } => session.save_as(path, overwrite).map(done),
        Order::Export {
            path,
            what,
            overwrite,
        } => session
            .export(path, what, overwrite)
            .map(|notices| json!(notices)),
        Order::Recent => Ok(value(session.recent())?),
        Order::ForgetRecent => {
            session.forget_recent();
            Ok(Value::Null)
        }
        Order::Recovery => Ok(value(session.recovery())?),
        Order::Recover(id) => session.recover(&id).map(done),
        Order::DiscardRecovery(id) => {
            session.discard_recovery(&id);
            Ok(Value::Null)
        }
    })
}

fn main() -> io::Result<()> {
    let home = std::env::args_os().nth(1).map_or_else(
        || std::env::temp_dir().join("zka-editor-serie"),
        PathBuf::from,
    );
    let mut session = Session::new(home);
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        // `"view"` y `"save"` sueltos, sin nada más que decir.
        let line = match line.trim() {
            "\"view\"" => r#"{"view":{}}"#,
            "\"save\"" => r#"{"save":{}}"#,
            other => other,
        };
        let answer = serde_json::from_str::<Order>(line)
            .map_err(|error| error.to_string())
            .and_then(|order| run(&mut session, order));
        let answer = match answer {
            Ok(Ok(found)) => json!({ "ok": found }),
            Ok(Err(problem)) => json!({ "error": problem }),
            Err(unread) => json!({ "error": { "kind": "order", "message": unread } }),
        };
        writeln!(out, "{answer}")?;
        out.flush()?;
    }
    Ok(())
}
