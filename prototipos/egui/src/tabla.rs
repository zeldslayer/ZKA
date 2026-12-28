//! La tabla grande: ordenar y buscar en otro hilo, y pedir solo lo que se ve.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use comun::{Columna, Tabla};
use eframe::egui;
use egui_extras::{Column, TableBuilder};

const ALTO_DE_FILA: f32 = 20.0;

#[derive(Clone, PartialEq)]
struct Consulta {
    texto: String,
    columna: Columna,
    descendente: bool,
}

struct Respuesta {
    tabla: Arc<Tabla>,
    indices: Vec<u32>,
    consulta: Consulta,
}

pub struct Panel {
    pedir: Sender<Consulta>,
    llegan: Receiver<Respuesta>,
    pedida: Consulta,
    vista: Option<Respuesta>,
    al_principio: bool,
}

impl Panel {
    pub fn nuevo(ctx: &egui::Context) -> Self {
        let (pedir, pedidas) = channel::<Consulta>();
        let (responder, llegan) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let tabla = Arc::new(Tabla::nueva());
            while let Ok(mut consulta) = pedidas.recv() {
                // Si se ha escrito más entretanto, solo interesa lo último.
                while let Ok(otra) = pedidas.try_recv() {
                    consulta = otra;
                }
                let indices =
                    tabla.consultar(&consulta.texto, consulta.columna, consulta.descendente);
                let respuesta = Respuesta {
                    tabla: Arc::clone(&tabla),
                    indices,
                    consulta,
                };
                if responder.send(respuesta).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        });
        let pedida = Consulta {
            texto: String::new(),
            columna: Columna::Apariciones,
            descendente: true,
        };
        let _ = pedir.send(pedida.clone());
        Self {
            pedir,
            llegan,
            pedida,
            vista: None,
            al_principio: false,
        }
    }

    pub fn recibir(&mut self) {
        while let Ok(respuesta) = self.llegan.try_recv() {
            self.vista = Some(respuesta);
            self.al_principio = true;
        }
    }

    pub fn cargada(&self) -> bool {
        self.vista.is_some()
    }

    pub fn mostrar(&mut self, ui: &mut egui::Ui) {
        let mut consulta = self.pedida.clone();
        ui.horizontal(|ui| {
            let rotulo = ui.strong("Buscar patrón:");
            ui.add(egui::TextEdit::singleline(&mut consulta.texto).desired_width(180.0))
                .labelled_by(rotulo.id);
            match &self.vista {
                Some(v) if v.consulta == self.pedida => {
                    ui.label(format!("{} filas", con_puntos(v.indices.len())));
                }
                _ => {
                    ui.label("Calculando…");
                }
            }
        });

        let ancho = ui.available_width();
        let mut tabla = TableBuilder::new(ui)
            .striped(true)
            .auto_shrink(false)
            .min_scrolled_height(0.0)
            .max_scroll_height(f32::INFINITY)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::exact(ancho * 0.2))
            .column(Column::exact(ancho * 0.2))
            .column(Column::exact(ancho * 0.2))
            .column(Column::remainder());
        if std::mem::take(&mut self.al_principio) {
            tabla = tabla.vertical_scroll_offset(0.0);
        }
        tabla
            .header(ALTO_DE_FILA + 2.0, |mut cabecera| {
                for (columna, nombre) in [
                    (Columna::Patron, "Patrón"),
                    (Columna::Apariciones, "Apariciones"),
                    (Columna::Porcentaje, "%"),
                    (Columna::Dedos, "Dedos"),
                ] {
                    cabecera.col(|ui| {
                        let activa = consulta.columna == columna;
                        let flecha = match (activa, consulta.descendente) {
                            (false, _) => "",
                            (true, false) => " ▲",
                            (true, true) => " ▼",
                        };
                        let titulo = format!("{nombre}{flecha}");
                        if ui.selectable_label(activa, titulo).clicked() {
                            consulta.descendente = activa && !consulta.descendente;
                            consulta.columna = columna;
                        }
                    });
                }
            })
            .body(|cuerpo| {
                let Some(vista) = &self.vista else {
                    return;
                };
                cuerpo.rows(ALTO_DE_FILA, vista.indices.len(), |mut linea| {
                    let i = linea.index();
                    for fila in vista.tabla.filas(&vista.indices[i..=i]) {
                        linea.col(|ui| {
                            ui.monospace(&fila.patron);
                        });
                        linea.col(|ui| {
                            ui.label(con_puntos(fila.apariciones as usize));
                        });
                        linea.col(|ui| {
                            ui.label(&fila.porcentaje_texto);
                        });
                        linea.col(|ui| {
                            ui.label(&fila.dedos);
                        });
                    }
                });
            });

        if consulta != self.pedida {
            self.pedida = consulta.clone();
            let _ = self.pedir.send(consulta);
        }
    }
}

/// Millares con punto, como se escribe en español.
fn con_puntos(n: usize) -> String {
    let cifras = n.to_string();
    let mut texto = String::new();
    for (i, c) in cifras.chars().enumerate() {
        if i > 0 && (cifras.len() - i).is_multiple_of(3) {
            texto.push('.');
        }
        texto.push(c);
    }
    texto
}
