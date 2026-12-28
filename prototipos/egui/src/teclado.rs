//! El teclado pintado: colores, zoom, desplazamiento e intercambios.

use std::ops::RangeInclusive;

use comun::{Clase, Tecla, Vista};
use eframe::egui::epaint::TextShape;
use eframe::egui::{
    Align2, Color32, CursorIcon, FontId, Key, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2,
};

pub const ZOOM: RangeInclusive<f64> = 50.0..=300.0;

/// Meñique, anular, corazón, índice y pulgar de la izquierda, y luego de la
/// derecha desde el pulgar: tema claro y tema oscuro.
const DEDOS: [[[u8; 3]; 2]; 10] = [
    [[244, 180, 180], [128, 52, 58]],
    [[250, 204, 156], [128, 80, 32]],
    [[240, 230, 150], [108, 100, 30]],
    [[188, 228, 168], [52, 104, 46]],
    [[212, 212, 216], [82, 82, 92]],
    [[196, 196, 180], [96, 92, 68]],
    [[160, 226, 216], [30, 102, 96]],
    [[174, 208, 248], [42, 80, 134]],
    [[206, 192, 248], [84, 66, 138]],
    [[242, 188, 228], [122, 54, 108]],
];

pub fn color_de_dedo(indice: usize, oscuro: bool) -> Color32 {
    let [r, g, b] = DEDOS[indice][usize::from(oscuro)];
    Color32::from_rgb(r, g, b)
}

/// Lo que se está arrastrando.
enum Arrastre {
    Tecla(String),
    Fondo,
}

pub struct Panel {
    /// En %; al 100 % el teclado entero cabe en su hueco.
    pub zoom: f64,
    pub giro: f64,
    pub por_carga: bool,
    desplazamiento: Vec2,
    arrastre: Option<Arrastre>,
    elegida: Option<String>,
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            zoom: 100.0,
            giro: 0.0,
            por_carga: false,
            desplazamiento: Vec2::ZERO,
            arrastre: None,
            elegida: None,
        }
    }
}

fn girar([x, y]: [f64; 2], [cx, cy]: [f64; 2], grados: f64) -> [f64; 2] {
    let (seno, coseno) = grados.to_radians().sin_cos();
    let (dx, dy) = (x - cx, y - cy);
    [cx + coseno * dx - seno * dy, cy + seno * dx + coseno * dy]
}

/// El paso de unidades de tecla a la pantalla, y al revés.
struct Lienzo<'a> {
    vista: &'a Vista,
    centro: Pos2,
    medio: [f64; 2],
    unidad: f64,
}

impl Lienzo<'_> {
    fn a_pantalla(&self, tecla: &Tecla, punto: [f64; 2]) -> Pos2 {
        let grupo = &self.vista.grupos[tecla.grupo];
        let propio = girar(punto, [tecla.x, tecla.y], tecla.giro);
        let [x, y] = girar(propio, grupo.pivote, grupo.angulo);
        self.centro
            + Vec2::new(
                ((x - self.medio[0]) * self.unidad) as f32,
                ((y - self.medio[1]) * self.unidad) as f32,
            )
    }

    /// Los rectángulos `[x0, y0, x1, y1]` de la tecla, sin girar.
    fn rectangulos(tecla: &Tecla) -> impl Iterator<Item = [f64; 4]> {
        let (x, y) = (tecla.x - tecla.w / 2.0, tecla.y - tecla.h / 2.0);
        let primero = [x, y, x + tecla.w, y + tecla.h];
        let segundo = tecla
            .extra
            .map(|[dx, dy, w, h]| [x + dx, y + dy, x + dx + w, y + dy + h]);
        std::iter::once(primero).chain(segundo)
    }

    /// La tecla que se ve bajo un punto de la pantalla: deshace el giro de la
    /// mitad y el de la tecla.
    fn tecla_en(&self, punto: Pos2) -> Option<&Tecla> {
        let d = punto - self.centro;
        let r = [
            f64::from(d.x) / self.unidad + self.medio[0],
            f64::from(d.y) / self.unidad + self.medio[1],
        ];
        // De atrás adelante: la última pintada es la que está encima.
        self.vista.teclas.iter().rev().find(|t| {
            let grupo = &self.vista.grupos[t.grupo];
            let sin_grupo = girar(r, grupo.pivote, -grupo.angulo);
            let [x, y] = girar(sin_grupo, [t.x, t.y], -t.giro);
            Self::rectangulos(t).any(|[a, b, c, d]| x >= a && x <= c && y >= b && y <= d)
        })
    }

    /// El contorno redondeado de un rectángulo encogido `margen` puntos.
    fn contorno(&self, tecla: &Tecla, [a, b, c, d]: [f64; 4], margen: f64) -> Vec<Pos2> {
        let m = margen / self.unidad;
        let (a, b, c, d) = (a + m, b + m, c - m, d - m);
        let radio = (0.12_f64).min((c - a) / 2.0).min((d - b) / 2.0).max(0.0);
        let esquinas = [
            (c - radio, b + radio, -90.0_f64),
            (c - radio, d - radio, 0.0),
            (a + radio, d - radio, 90.0),
            (a + radio, b + radio, 180.0),
        ];
        esquinas
            .into_iter()
            .flat_map(|(x, y, desde)| {
                (0..=3).map(move |i| {
                    let (seno, coseno) = (desde + f64::from(i) * 30.0).to_radians().sin_cos();
                    [x + radio * coseno, y + radio * seno]
                })
            })
            .map(|p| self.a_pantalla(tecla, p))
            .collect()
    }

    /// Borde y relleno. En las teclas de dos rectángulos (Intro ISO) se pintan
    /// los dos bordes antes que los rellenos para que se vean como una pieza.
    fn pintar_forma(&self, p: &Painter, tecla: &Tecla, relleno: Color32, borde: Stroke) {
        let margen = 1.5;
        for r in Self::rectangulos(tecla) {
            let puntos = self.contorno(tecla, r, margen);
            p.add(Shape::convex_polygon(puntos, borde.color, Stroke::NONE));
        }
        for r in Self::rectangulos(tecla) {
            let puntos = self.contorno(tecla, r, margen + f64::from(borde.width));
            p.add(Shape::convex_polygon(puntos, relleno, Stroke::NONE));
        }
    }

    fn pintar_texto(&self, p: &Painter, tecla: &Tecla, color: Color32) {
        let Some(texto) = &tecla.texto else {
            return;
        };
        let corto = texto.chars().count() <= 2;
        let unidad = self.unidad as f32;
        // Las muertas son marcas sueltas (´ ` ¨): al tamaño de una letra no se ven.
        let parte = match (tecla.clase, corto) {
            (Some(Clase::Muerta), _) => 0.65,
            (_, true) => 0.42,
            (_, false) => 0.26,
        };
        let mut puntos = unidad * parte;
        let hueco = tecla.w as f32 * unidad - 7.0;
        let mut galera = p.layout_no_wrap(texto.clone(), FontId::proportional(puntos), color);
        if galera.size().x > hueco {
            puntos *= hueco / galera.size().x;
            galera = p.layout_no_wrap(texto.clone(), FontId::proportional(puntos), color);
        }
        let angulo = (tecla.giro + self.vista.grupos[tecla.grupo].angulo).to_radians() as f32;
        let centro = self.a_pantalla(tecla, [tecla.x, tecla.y]);
        let posicion = centro - galera.size() / 2.0;
        p.add(
            TextShape::new(posicion, galera, color)
                .with_angle_and_anchor(angulo, Align2::CENTER_CENTER),
        );
    }
}

fn mezclar(de: Color32, a: Color32, cuanto: f64) -> Color32 {
    let t = cuanto.clamp(0.0, 1.0) as f32;
    let canal = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(
        canal(de.r(), a.r()),
        canal(de.g(), a.g()),
        canal(de.b(), a.b()),
    )
}

fn indice_de_dedo(codigo: &str) -> Option<usize> {
    ["LP", "LR", "LM", "LI", "LT", "RT", "RI", "RM", "RR", "RP"]
        .iter()
        .position(|d| *d == codigo)
}

impl Panel {
    /// Al cambiar de teclado no vale nada de lo que se tenía entre manos.
    pub fn olvidar(&mut self) {
        self.desplazamiento = Vec2::ZERO;
        self.arrastre = None;
        self.elegida = None;
    }

    /// Pinta y atiende el teclado. Da las dos teclas que haya que intercambiar.
    pub fn mostrar(&mut self, ui: &mut Ui, vista: &Vista, alto: f32) -> Option<(String, String)> {
        let hueco = Vec2::new(ui.available_width(), alto);
        let (area, respuesta) = ui.allocate_exact_size(hueco, Sense::click_and_drag());

        if respuesta.contains_pointer() {
            let factor = ui.input(|i| i.zoom_delta());
            self.zoom = (self.zoom * f64::from(factor)).clamp(*ZOOM.start(), *ZOOM.end());
        }

        let [x0, y0, x1, y1] = vista.limites;
        let cabe = (f64::from(area.width()) / (x1 - x0)).min(f64::from(area.height()) / (y1 - y0));
        let unidad = cabe * 0.97 * self.zoom / 100.0;
        // Que el teclado no se pueda perder fuera del hueco.
        let tope = Vec2::new(
            ((x1 - x0) * unidad) as f32 + area.width(),
            ((y1 - y0) * unidad) as f32 + area.height(),
        ) / 2.0
            - Vec2::splat(40.0);
        let tope = tope.max(Vec2::ZERO);
        self.desplazamiento = self.desplazamiento.clamp(-tope, tope);
        let lienzo = Lienzo {
            vista,
            centro: area.center() + self.desplazamiento,
            medio: [(x0 + x1) / 2.0, (y0 + y1) / 2.0],
            unidad,
        };

        let puntero = respuesta.interact_pointer_pos();
        if respuesta.drag_started() {
            let origen = ui.input(|i| i.pointer.press_origin()).or(puntero);
            let tecla = origen.and_then(|p| lienzo.tecla_en(p));
            self.arrastre = Some(match tecla {
                Some(t) => Arrastre::Tecla(t.id.clone()),
                None => Arrastre::Fondo,
            });
            self.elegida = None;
        }
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            self.arrastre = None;
            self.elegida = None;
        }

        let destino = match &self.arrastre {
            Some(Arrastre::Tecla(origen)) => puntero
                .filter(|p| area.contains(*p))
                .and_then(|p| lienzo.tecla_en(p))
                .filter(|t| t.id != *origen)
                .map(|t| t.id.clone()),
            Some(Arrastre::Fondo) => {
                self.desplazamiento += respuesta.drag_delta();
                None
            }
            None => None,
        };

        let mut cambio = None;
        if respuesta.drag_stopped() {
            if let (Some(Arrastre::Tecla(origen)), Some(destino)) = (self.arrastre.take(), &destino)
            {
                cambio = Some((origen, destino.clone()));
            }
        }
        // Sin arrastrar: elegir una y luego otra.
        if respuesta.clicked() {
            let tocada = puntero
                .and_then(|p| lienzo.tecla_en(p))
                .map(|t| t.id.clone());
            match (self.elegida.take(), tocada) {
                (Some(a), Some(b)) if a != b => cambio = Some((a, b)),
                (None, Some(b)) => self.elegida = Some(b),
                _ => {}
            }
        }

        self.pintar(ui, area, &lienzo, destino.as_deref(), puntero);
        cambio
    }

    fn pintar(
        &self,
        ui: &Ui,
        area: Rect,
        lienzo: &Lienzo<'_>,
        destino: Option<&str>,
        puntero: Option<Pos2>,
    ) {
        let p = ui.painter_at(area);
        let oscuro = ui.visuals().dark_mode;
        let tinta = ui.visuals().text_color();
        let (vacia, linea, resalte, muerta) = if oscuro {
            (
                Color32::from_rgb(52, 52, 58),
                Color32::from_rgb(130, 130, 140),
                Color32::from_rgb(255, 196, 0),
                Color32::from_rgb(255, 214, 120),
            )
        } else {
            (
                Color32::from_rgb(238, 238, 240),
                Color32::from_rgb(120, 120, 130),
                Color32::from_rgb(208, 72, 0),
                Color32::from_rgb(150, 40, 0),
            )
        };
        let caliente = if oscuro {
            Color32::from_rgb(170, 60, 40)
        } else {
            Color32::from_rgb(255, 130, 90)
        };
        let origen = match &self.arrastre {
            Some(Arrastre::Tecla(id)) => Some(id.as_str()),
            _ => None,
        };

        let mut encima = Vec::new();
        for tecla in &lienzo.vista.teclas {
            let id = Some(tecla.id.as_str());
            let relleno = if self.por_carga {
                mezclar(vacia, caliente, tecla.intensidad)
            } else {
                tecla
                    .dedo
                    .and_then(indice_de_dedo)
                    .map_or(vacia, |i| color_de_dedo(i, oscuro))
            };
            let marcada = id == destino || id == origen || id == self.elegida.as_deref();
            if marcada {
                encima.push((tecla, relleno));
                continue;
            }
            lienzo.pintar_forma(&p, tecla, relleno, Stroke::new(1.0, linea));
            let color = if tecla.clase == Some(Clase::Muerta) {
                muerta
            } else {
                tinta
            };
            lienzo.pintar_texto(&p, tecla, color);
        }
        // Las marcadas van encima del resto.
        for (tecla, relleno) in encima {
            let es_destino = Some(tecla.id.as_str()) == destino;
            let ancho = if es_destino { 5.0 } else { 3.0 };
            let relleno = if es_destino {
                mezclar(relleno, resalte, 0.35)
            } else {
                relleno
            };
            lienzo.pintar_forma(&p, tecla, relleno, Stroke::new(ancho, resalte));
            lienzo.pintar_texto(&p, tecla, tinta);
        }

        // Lo que se lleva, junto al puntero.
        if let (Some(origen), Some(donde)) = (origen, puntero) {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            let tecla = lienzo.vista.teclas.iter().find(|t| t.id == origen);
            if let Some(texto) = tecla.and_then(|t| t.texto.clone()) {
                let galera = p.layout_no_wrap(texto, FontId::proportional(20.0), tinta);
                let caja = Rect::from_center_size(
                    donde + Vec2::new(22.0, -22.0),
                    galera.size() + Vec2::new(14.0, 8.0),
                );
                p.rect_filled(caja, 5.0, ui.visuals().window_fill);
                let borde = Stroke::new(2.0, resalte);
                p.rect_stroke(caja, 5.0, borde, eframe::egui::StrokeKind::Outside);
                p.galley(caja.center() - galera.size() / 2.0, galera, tinta);
            }
        }
    }
}
