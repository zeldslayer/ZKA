//! PROTOTIPO de U12, desechable: la ventana con egui. Lo que no es dibujar está
//! en `comun`.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod tabla;
mod teclado;

use std::collections::VecDeque;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};

use comun::{Capa, Cifra, Estado, Medidas, Mesa, Nivel, Tarea, Teclado, Ventana, GIRO_MAXIMO};
use eframe::egui;
use eframe::egui_wgpu::{wgpu, WgpuSetup};

const DURACION: Duration = Duration::from_secs(10);
/// Si `--probar` no ha acabado para entonces, algo va mal.
const PLAZO: Duration = Duration::from_secs(60);
const VENTANA_DE_CUADROS: Duration = Duration::from_secs(5);

fn main() -> ExitCode {
    let inicio = Instant::now();
    let mut argumentos = std::env::args_os().skip(1);
    let probar = match (argumentos.next(), argumentos.next()) {
        (None, _) => None,
        (Some(a), Some(ruta)) if a == "--probar" => Some(PathBuf::from(ruta)),
        _ => {
            eprintln!("uso: prototipo-egui [--probar ARCHIVO]");
            return ExitCode::from(2);
        }
    };
    if probar.is_some() {
        std::thread::spawn(|| {
            std::thread::sleep(PLAZO);
            std::process::exit(2);
        });
    }

    let mut opciones = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ZKA · prototipo egui")
            .with_inner_size([1280.0, 720.0]),
        ..Default::default()
    };
    // En Windows, DirectX 12 antes que Vulkan: es el que tiene WARP. La
    // variable WGPU_BACKEND sigue mandando.
    if cfg!(windows) && wgpu::Backends::from_env().is_none() {
        if let WgpuSetup::CreateNew(nueva) = &mut opciones.wgpu_options.wgpu_setup {
            nueva.instance_descriptor.backends = wgpu::Backends::DX12 | wgpu::Backends::GL;
        }
    }

    let probado = Arc::new(AtomicBool::new(false));
    let suyo = Arc::clone(&probado);
    let quiere_probar = probar.is_some();
    let resultado = eframe::run_native(
        "zka-prototipo-egui",
        opciones,
        Box::new(move |cc| Ok(Box::new(App::nueva(cc, inicio, probar, suyo)))),
    );
    match resultado {
        Ok(()) if !quiere_probar || probado.load(Ordering::Relaxed) => ExitCode::SUCCESS,
        Ok(()) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("no se puede abrir la ventana: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Toma las medidas en otro hilo: recorrer los procesos tarda.
fn pedir_medidas(ctx: &egui::Context, milisegundos: u64) -> Receiver<Medidas> {
    let (enviar, recibir) = channel();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let _ = enviar.send(Medidas::tomar(milisegundos));
        ctx.request_repaint();
    });
    recibir
}

struct App {
    mesa: Mesa,
    teclado: teclado::Panel,
    tabla: tabla::Panel,
    tarea: Option<Tarea>,
    /// Por qué `comun` ha rechazado el último intercambio.
    aviso: Option<String>,
    motor: String,

    inicio: Instant,
    cuadros: u64,
    arranque_ms: Option<u64>,
    medidas: Option<Medidas>,
    pendientes: Option<Receiver<Medidas>>,
    copiar: bool,
    anterior: Instant,
    tiempos: VecDeque<(Instant, f64)>,

    probar: Option<PathBuf>,
    probado: Arc<AtomicBool>,
}

impl App {
    fn nueva(
        cc: &eframe::CreationContext<'_>,
        inicio: Instant,
        probar: Option<PathBuf>,
        probado: Arc<AtomicBool>,
    ) -> Self {
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
        // La fuente proporcional de egui no trae ▲ ▼ ni las flechas; Hack, sí.
        let mut fuentes = egui::FontDefinitions::default();
        if let Some(familia) = fuentes.families.get_mut(&egui::FontFamily::Proportional) {
            familia.push("Hack".to_owned());
        }
        cc.egui_ctx.set_fonts(fuentes);
        cc.egui_ctx.all_styles_mut(|estilo| {
            use egui::{FontId, TextStyle};
            for (cual, puntos) in [
                (TextStyle::Body, 14.5),
                (TextStyle::Button, 14.5),
                (TextStyle::Small, 12.5),
                (TextStyle::Heading, 18.0),
            ] {
                estilo
                    .text_styles
                    .insert(cual, FontId::proportional(puntos));
            }
            // El gris de fábrica se lee mal, sobre todo en el tema oscuro.
            let visuales = &mut estilo.visuals;
            visuales.override_text_color = Some(if visuales.dark_mode {
                egui::Color32::from_gray(225)
            } else {
                egui::Color32::from_gray(20)
            });
        });
        let motor = match &cc.wgpu_render_state {
            Some(estado) => {
                let adaptador = estado.adapter.get_info();
                let software = if adaptador.device_type == wgpu::DeviceType::Cpu {
                    " (por software)"
                } else {
                    ""
                };
                format!("egui 0.38, wgpu {:?}{software}", adaptador.backend)
            }
            None => "egui 0.38".to_owned(),
        };
        Self {
            mesa: Mesa::nueva(),
            teclado: teclado::Panel::default(),
            tabla: tabla::Panel::nuevo(&cc.egui_ctx),
            tarea: None,
            aviso: None,
            motor,
            inicio,
            cuadros: 0,
            arranque_ms: None,
            medidas: None,
            pendientes: None,
            copiar: false,
            anterior: inicio,
            tiempos: VecDeque::new(),
            probar,
            probado,
        }
    }

    /// Apunta lo que ha tardado el último cuadro. El hueco entre dos cuadros
    /// solo cuenta si se había pedido repintar enseguida: si no, es reposo.
    fn medir_cuadro(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        let ahora = Instant::now();
        let hueco = ahora.duration_since(self.anterior).as_secs_f64() * 1000.0;
        self.anterior = ahora;
        let trabajo = frame.info().cpu_usage.map(|s| f64::from(s) * 1000.0);
        let seguido = self.cuadros > 2 && ctx.requested_repaint_last_pass();
        let medido = trabajo.into_iter().chain(seguido.then_some(hueco));
        if let Some(ms) = medido.reduce(f64::max) {
            self.tiempos.push_back((ahora, ms));
        }
        while self
            .tiempos
            .front()
            .is_some_and(|(cuando, _)| ahora.duration_since(*cuando) > VENTANA_DE_CUADROS)
        {
            self.tiempos.pop_front();
        }
    }

    fn ventana(&self, ctx: &egui::Context) -> Ventana {
        let tamano = ctx.content_rect().size();
        Ventana {
            peor_cuadro_ms: self.tiempos.iter().map(|t| t.1).reduce(f64::max),
            escala: f64::from(ctx.pixels_per_point()),
            ancho: tamano.x.round() as u32,
            alto: tamano.y.round() as u32,
        }
    }

    fn atender_medidas(&mut self, ctx: &egui::Context) {
        // El primer cuadro ya está en pantalla cuando empieza el segundo.
        if self.arranque_ms.is_none() {
            if self.cuadros < 2 {
                ctx.request_repaint();
                return;
            }
            self.arranque_ms = Some(self.inicio.elapsed().as_millis() as u64);
        }
        let Some(arranque) = self.arranque_ms else {
            return;
        };
        // La memoria se toma con la tabla ya cargada.
        if self.medidas.is_none() && self.pendientes.is_none() && self.tabla.cargada() {
            self.pendientes = Some(pedir_medidas(ctx, arranque));
        }
        let Some(llegadas) = self.pendientes.as_ref().and_then(|r| r.try_recv().ok()) else {
            return;
        };
        self.pendientes = None;
        if std::mem::take(&mut self.copiar) {
            ctx.copy_text(llegadas.texto(&self.motor, &self.ventana(ctx)));
        }
        if let Some(ruta) = self.probar.take() {
            let escrito = serde_json::to_string_pretty(&llegadas)
                .map_err(std::io::Error::from)
                .and_then(|json| std::fs::write(&ruta, json));
            match escrito {
                Ok(()) => self.probado.store(true, Ordering::Relaxed),
                Err(error) => eprintln!("no se puede escribir {}: {error}", ruta.display()),
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.medidas = Some(llegadas);
    }

    fn barra(&mut self, ui: &mut egui::Ui, vista: &comun::Vista) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.strong("Teclado:");
            let mut cual = vista.teclado;
            ui.selectable_value(&mut cual, Teclado::Iso, "ISO");
            ui.selectable_value(&mut cual, Teclado::Ergodox, "ErgoDox");
            if cual != vista.teclado {
                self.mesa.elegir_teclado(cual);
                self.teclado.olvidar();
                self.aviso = None;
            }
            ui.separator();
            ui.strong("Capa:");
            let mut capa = vista.capa;
            ui.selectable_value(&mut capa, Capa::Base, "Base");
            ui.selectable_value(&mut capa, Capa::Numeros, "Números");
            self.mesa.elegir_capa(capa);
            ui.separator();
            ui.strong("Nivel:");
            let mut nivel = vista.nivel;
            for (valor, nombre) in [
                (Nivel::Normal, "Normal"),
                (Nivel::Shift, "Shift"),
                (Nivel::AltGr, "AltGr"),
                (Nivel::ShiftAltGr, "Shift+AltGr"),
            ] {
                ui.selectable_value(&mut nivel, valor, nombre);
            }
            self.mesa.elegir_nivel(nivel);
            ui.separator();
            ui.strong("Colores:");
            ui.selectable_value(&mut self.teclado.por_carga, false, "Dedo");
            ui.selectable_value(&mut self.teclado.por_carga, true, "Carga");
        });
        ui.horizontal_wrapped(|ui| {
            ui.strong("Zoom:");
            ui.add(
                egui::Slider::new(&mut self.teclado.zoom, teclado::ZOOM)
                    .integer()
                    .suffix(" %"),
            );
            ui.separator();
            ui.strong("Giro:");
            ui.add(
                egui::Slider::new(&mut self.teclado.giro, 0.0..=GIRO_MAXIMO)
                    .integer()
                    .suffix("°"),
            );
            ui.separator();
            let deshacer = egui::Button::new("Deshacer");
            if ui.add_enabled(vista.puede_deshacer, deshacer).clicked() {
                self.mesa.deshacer();
                self.aviso = None;
            }
            let rehacer = egui::Button::new("Rehacer");
            if ui.add_enabled(vista.puede_rehacer, rehacer).clicked() {
                self.mesa.rehacer();
                self.aviso = None;
            }
            if ui.button("Volver al principio").clicked() {
                self.mesa.reiniciar();
                self.aviso = None;
            }
            if let Some(aviso) = &self.aviso {
                ui.colored_label(ui.visuals().error_fg_color, aviso);
            }
        });
    }

    fn resultados(&self, ui: &mut egui::Ui) {
        let resultados = self.mesa.resultados();
        let texto = |c: &Option<Cifra>| {
            c.as_ref()
                .map_or_else(|| "no disponible".to_owned(), |c| c.texto.clone())
        };
        let diferencia = |c: &Option<Cifra>| {
            c.as_ref()
                .and_then(|c| c.diferencia_texto.clone())
                .unwrap_or_else(|| "—".to_owned())
        };
        ui.heading("Resultados");
        egui::Grid::new("cifras")
            .num_columns(3)
            .striped(true)
            .show(ui, |ui| {
                ui.label("");
                ui.strong("Ahora");
                ui.strong("Dif.");
                ui.end_row();
                for (nombre, cifra) in [
                    ("SFB", &resultados.sfb),
                    ("Alternancia", &resultados.alternancia),
                    ("Cobertura", &resultados.cobertura),
                ] {
                    ui.label(nombre);
                    ui.label(texto(cifra));
                    ui.label(diferencia(cifra));
                    ui.end_row();
                }
                ui.strong("Carga por dedo");
                ui.end_row();
                for (i, carga) in resultados.dedos.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let lado = egui::vec2(10.0, 10.0);
                        let (rect, _) = ui.allocate_exact_size(lado, egui::Sense::hover());
                        let color = teclado::color_de_dedo(i, ui.visuals().dark_mode);
                        ui.painter().rect_filled(rect, 2.0, color);
                        ui.label(carga.nombre);
                    });
                    ui.label(texto(&carga.cifra));
                    ui.label(diferencia(&carga.cifra));
                    ui.end_row();
                }
            });
        ui.small("Diferencia en puntos respecto al principio.");
        ui.small(format!(
            "Análisis: {} ms",
            format!("{:.2}", resultados.milisegundos).replace('.', ",")
        ));
    }

    fn tarea(&mut self, ui: &mut egui::Ui) {
        let estado = self.tarea.as_ref().map(Tarea::estado);
        let corriendo = estado == Some(Estado::Corriendo);
        ui.horizontal(|ui| {
            ui.strong("Tarea:");
            let iniciar = egui::Button::new("Iniciar");
            if ui.add_enabled(!corriendo, iniciar).clicked() {
                self.tarea = Some(Tarea::iniciar(DURACION));
                ui.ctx().request_repaint();
            }
            let cancelar = egui::Button::new("Cancelar");
            if ui.add_enabled(corriendo, cancelar).clicked() {
                if let Some(tarea) = &self.tarea {
                    tarea.cancelar();
                }
                ui.ctx().request_repaint();
            }
            ui.label(match estado {
                None => "Sin iniciar",
                Some(Estado::Corriendo) => "En marcha",
                Some(Estado::Terminada) => "Terminada",
                Some(Estado::Cancelada) => "Cancelada",
            });
            let progreso = self.tarea.as_ref().map_or(0.0, Tarea::progreso);
            ui.add(egui::ProgressBar::new(progreso).show_percentage());
        });
        if corriendo {
            ui.ctx().request_repaint_after(Duration::from_millis(50));
        }
    }

    fn pie(&mut self, ui: &mut egui::Ui) {
        let ventana = self.ventana(ui.ctx());
        ui.horizontal_wrapped(|ui| {
            if ui.button("Copiar medidas").clicked() {
                if let (Some(arranque), None) = (self.arranque_ms, &self.pendientes) {
                    self.copiar = true;
                    self.pendientes = Some(pedir_medidas(ui.ctx(), arranque));
                }
            }
            match &self.medidas {
                Some(medidas) => {
                    let texto = medidas.texto(&self.motor, &ventana);
                    ui.small(texto.replace('\n', "  ·  "));
                }
                None => {
                    ui.small("Midiendo…");
                }
            }
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.cuadros += 1;
        self.medir_cuadro(&ctx, frame);
        self.tabla.recibir();
        self.atender_medidas(&ctx);

        let vista = self.mesa.vista(self.teclado.giro);
        egui::Panel::top("barra").show(ui, |ui| self.barra(ui, &vista));
        egui::Panel::bottom("pie").show(ui, |ui| self.pie(ui));
        egui::Panel::right("resultados")
            .resizable(false)
            .exact_size(280.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| self.resultados(ui));
            });
        egui::Panel::bottom("tarea").show(ui, |ui| self.tarea(ui));
        egui::CentralPanel::default().show(ui, |ui| {
            // La barra puede haber cambiado algo en este mismo cuadro.
            let alto = (ui.available_height() * 0.55).max(120.0);
            let vista = self.mesa.vista(self.teclado.giro);
            if let Some((a, b)) = self.teclado.mostrar(ui, &vista, alto) {
                self.aviso = self.mesa.intercambiar(&a, &b).err();
                ctx.request_repaint();
            }
            ui.separator();
            self.tabla.mostrar(ui);
        });
    }
}
