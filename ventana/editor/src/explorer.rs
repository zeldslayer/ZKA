//! El explorador de patrones. Calcula en un hilo propio, donde solo cuenta la
//! última petición, y guarda del resultado las posiciones de sus filas: los
//! textos se escriben al pedirlos por tramos.

use std::ops::Range;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

use serde::{Deserialize, Serialize};
use zka_core::corpus::Profile;
use zka_core::explore::{
    family as named, graphemes, shares, By, Data, Listing, NotCounted, Query, Source,
};
use zka_core::presentation::foreign::readable;
use zka_core::presentation::notes;
use zka_core::presentation::number::Format;
use zka_core::presentation::table::{compared, figures};
use zka_core::statistics::{Family, Pattern};

use crate::project::{self, Target};
use crate::words::{LANG, WRITER};

/// Las columnas de la tabla, y por la que se ordena.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Column {
    /// El patrón; siempre ascendente, como en la consola.
    Pattern,
    /// El conteo.
    Count,
    /// El porcentaje de la familia.
    #[default]
    Share,
    /// Veces por cada 100 grafemas.
    PerHundred,
    /// Al comparar, el porcentaje en A.
    ShareA,
    /// Al comparar, el porcentaje en B.
    ShareB,
    /// Al comparar, el tamaño de B−A, como en la consola.
    Difference,
}

/// Qué se quiere ver.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TableRequest {
    /// `n1`, `n2`, `n3` o `sD`.
    pub family: String,
    /// El texto B con que comparar; A es el elegido.
    pub compare: Option<Target>,
    /// Los grafemas buscados, seguidos; vacío es no buscar. El espacio se puede
    /// escribir como `␠`, y todo como `U+0020`, como en la consola.
    pub search: String,
    /// Solo patrones con algún carácter invisible.
    pub invisible: bool,
    /// La columna por la que se ordena.
    pub column: Column,
    /// De menor a mayor.
    pub ascending: bool,
    /// Decimales, de 0 a 8.
    pub decimals: u8,
}

impl Default for TableRequest {
    fn default() -> Self {
        Self {
            family: "n1".to_owned(),
            compare: None,
            search: String::new(),
            invisible: false,
            column: Column::default(),
            ascending: false,
            decimals: 2,
        }
    }
}

/// En qué está la tabla.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TableState {
    /// No hay proyecto.
    NoProject,
    /// No hay texto elegido.
    NoText,
    /// No se ha pedido nada.
    #[default]
    NotAsked,
    /// Calculando; lo que se da es lo anterior, si lo hay.
    Computing,
    /// Lo que se da es lo pedido.
    Current,
    /// No se puede; ver el mensaje.
    Error,
}

/// La tabla sin sus filas, que se piden aparte.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Table {
    /// En qué está.
    pub state: TableState,
    /// Por qué no se puede.
    pub message: Option<String>,
    /// Cambia con cada resultado: las filas son las de este.
    pub revision: u64,
    /// El texto, como se escribe en las órdenes.
    pub label: Option<String>,
    /// El texto B, si se compara.
    pub compared: Option<String>,
    /// La familia.
    pub family: String,
    /// Las que se pueden pedir.
    pub families: Vec<String>,
    /// Las columnas, en su orden.
    pub columns: Vec<Column>,
    /// Por cuál está ordenada.
    pub sorted: Column,
    /// De menor a mayor.
    pub ascending: bool,
    /// Las ventanas de la familia; `None` si no se saben.
    pub windows: Option<String>,
    /// Patrones distintos observados.
    pub distinct: Option<usize>,
    /// Las filas que hay.
    pub total: usize,
    /// Lo que hay que saber junto a las cifras.
    pub notes: Vec<String>,
}

/// Una fila ya escrita.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TableRow {
    /// El patrón, con `␠` por el espacio y lo invisible a la vista.
    pub pattern: String,
    /// Las demás columnas; `—` lo que no se sabe.
    pub cells: Vec<String>,
}

/// Qué calcular.
#[derive(Debug, Clone)]
pub(crate) struct Job {
    pub project: PathBuf,
    /// Cambia cada vez que se abre un proyecto: lo cargado deja de valer.
    pub opened: u64,
    pub target: Target,
    pub request: TableRequest,
}

/// La familia, qué parte lista de ella una tabla externa y si sus porcentajes
/// son de lo listado.
type Coverage = (Family, Option<(u128, u128)>, bool);

/// Un texto cargado: lo que hace falta de él, sin el corpus.
struct Text {
    opened: u64,
    target: Target,
    label: String,
    families: Vec<Family>,
    lists: Vec<(Family, Arc<Listing>)>,
    /// Las reglas con que se procesó.
    rules: Vec<Profile>,
    /// De una tabla externa, lo que dice su cobertura en cada familia.
    coverage: Vec<Coverage>,
}

impl Text {
    fn load(job: &Job, target: &Target) -> Result<Self, String> {
        let source: Source = project::source(&job.project, target).map_err(|p| p.message)?;
        let families = source.families();
        let lists = families.iter().filter_map(|family| {
            let distribution = source.distribution(*family).ok()?;
            Some((*family, Arc::new(distribution.listing())))
        });
        let coverage = match &source.data {
            Data::External(profile) => {
                let tables = profile.tables().iter();
                tables
                    .map(|table| (table.family(), table.coverage(), table.of_listed()))
                    .collect()
            }
            _ => Vec::new(),
        };
        Ok(Self {
            coverage,
            rules: source.rules().into_iter().cloned().collect(),
            opened: job.opened,
            target: target.clone(),
            lists: lists.collect(),
            families,
            label: source.label.clone(),
        })
    }

    fn list(&self, family: Family) -> Result<Arc<Listing>, String> {
        let found = self.lists.iter().find(|(it, _)| *it == family);
        found.map(|(_, list)| list.clone()).ok_or_else(|| {
            let missing = NotCounted {
                family,
                lacking: vec![self.label.clone()],
            };
            notes::not_counted(&missing, LANG)
        })
    }

    /// Que es una tabla ajena y cuánto cubre; nada de lo demás.
    fn external(&self, family: Family, format: Format) -> Option<String> {
        let (_, listed, of_listed) = self.coverage.iter().find(|it| it.0 == family)?;
        let coverage = notes::coverage_of(*listed, *of_listed, format, LANG);
        Some(notes::external_line(&coverage, LANG))
    }
}

/// Un resultado: la tabla y de qué salen sus filas.
struct Shown {
    table: Table,
    family: Family,
    format: Format,
    lines: Lines,
    /// El patrón entero que se buscó.
    wanted: Option<Pattern>,
    target: (u64, Target),
}

/// De qué salen las filas: posiciones en las listas, no textos.
enum Lines {
    One(Arc<Listing>, Vec<Option<u32>>),
    Two([Arc<Listing>; 2], Vec<[Option<u32>; 2]>),
}

impl Shown {
    fn len(&self) -> usize {
        match &self.lines {
            Lines::One(_, index) => index.len(),
            Lines::Two(_, index) => index.len(),
        }
    }

    fn row(&self, at: usize) -> TableRow {
        // Sin posición solo está el patrón buscado, que no se observó.
        let written = |pattern: Option<&Pattern>| {
            let pattern = pattern.or(self.wanted.as_ref());
            pattern.map_or_else(String::new, |it| readable(it, self.family))
        };
        match &self.lines {
            Lines::One(list, index) => {
                let found = index[at];
                let cells = list.raw(found).map_or_else(Vec::new, |raw| {
                    let [count, _, share, per_100] = figures(list.figures(), raw, self.format);
                    [count, share, per_100]
                        .map(|cell| if cell.is_empty() { "—".into() } else { cell })
                        .to_vec()
                });
                TableRow {
                    pattern: written(found.map(|at| list.pattern(at))),
                    cells,
                }
            }
            Lines::Two([a, b], index) => {
                let [one, other] = index[at];
                let row = [a.raw(one), b.raw(other)];
                let found = shares(a.figures(), b.figures(), &row);
                let pattern = one
                    .map(|at| a.pattern(at))
                    .or_else(|| other.map(|at| b.pattern(at)));
                TableRow {
                    pattern: written(pattern),
                    cells: compared(found, self.format, "—").to_vec(),
                }
            }
        }
    }
}

/// La consulta de un pedido. Del largo de la familia, lo buscado es el patrón
/// entero; más corto, va seguido dentro de él.
fn query(request: &TableRequest, family: Family) -> Result<Query, String> {
    let mut query = Query::new(family);
    query.invisible = request.invisible;
    if request.search.is_empty() {
        return Ok(query);
    }
    let written = request.search.replace('␠', " ");
    let found = graphemes(&written).filter(|it| !it.is_empty());
    let found = found.ok_or("búsqueda no válida")?;
    if found.len() == family.pattern_length() {
        query.pattern = Some(found);
    } else if found.len() == 1 {
        query.contains = found.into_iter().next();
    } else {
        query.within = Some(found);
    }
    Ok(query)
}

/// La familia y la consulta de un pedido, sin su orden.
pub(crate) fn query_of(request: &TableRequest) -> Result<(Family, Query), String> {
    let family = named(&request.family).ok_or("esa familia no existe")?;
    Ok((family, query(request, family)?))
}

/// La tabla de un pedido sobre un texto, o sobre dos.
fn shown(job: &Job, a: &Text, b: Option<&Text>) -> Result<Shown, String> {
    let request = &job.request;
    let (family, mut query) = query_of(request)?;
    if request.decimals > 8 {
        return Err("los decimales van de 0 a 8".to_owned());
    }
    let format = Format {
        decimals: usize::from(request.decimals),
        ..WRITER.format
    };
    query.by_pattern = request.column == Column::Pattern;
    query.ascending = request.ascending;
    let mut table = Table {
        state: TableState::Current,
        label: Some(a.label.clone()),
        compared: b.map(|b| b.label.clone()),
        family: request.family.clone(),
        families: families(a, b),
        ascending: request.ascending,
        ..Table::default()
    };
    let list = a.list(family)?;
    let lines = match b {
        None => {
            table.columns = vec![
                Column::Pattern,
                Column::Count,
                Column::Share,
                Column::PerHundred,
            ];
            table.sorted = match request.column {
                Column::ShareA | Column::ShareB | Column::Difference => Column::Share,
                column => column,
            };
            let windows = list.figures().windows;
            table.windows = Some(windows.map_or_else(|| "—".to_owned(), |it| it.to_string()));
            table.distinct = Some(list.distinct());
            table.notes.extend(a.external(family, format));
            let index = query.select(&list);
            table.total = index.len();
            Lines::One(list, index)
        }
        Some(b) => {
            table.columns = vec![
                Column::Pattern,
                Column::ShareA,
                Column::ShareB,
                Column::Difference,
            ];
            table.sorted = match request.column {
                Column::Count | Column::Share | Column::PerHundred => Column::Difference,
                column => column,
            };
            let by = match table.sorted {
                Column::ShareA => By::A,
                Column::ShareB => By::B,
                _ => By::Difference,
            };
            let other = b.list(family)?;
            let selected = query.select_compared(&list, &other, by);
            let mut rules = a.rules.iter().chain(&b.rules);
            let first = rules.next();
            if rules.any(|rule| Some(rule) != first) {
                table.notes.push(notes::different_rules(LANG).to_owned());
            }
            if selected.approximate {
                let note = notes::approximate_difference(LANG);
                table.notes.push(note.to_owned());
            }
            let external = [a, b].into_iter().filter_map(|text| {
                let found = text.external(family, format)?;
                Some(format!("{}: {found}", text.label))
            });
            table.notes.extend(external);
            table.total = selected.rows.len();
            Lines::Two([list, other], selected.rows)
        }
    };
    Ok(Shown {
        table,
        family,
        format,
        lines,
        wanted: query.pattern,
        target: (job.opened, job.target.clone()),
    })
}

/// Las familias que se pueden pedir: al comparar, las de los dos.
fn families(a: &Text, b: Option<&Text>) -> Vec<String> {
    let shared = a.families.iter();
    let shared = shared.filter(|family| b.is_none_or(|b| b.families.contains(family)));
    shared.map(|family| notes::family_code(*family)).collect()
}

#[derive(Default)]
struct Inner {
    job: Option<Arc<Job>>,
    /// El número del último pedido o anulación.
    latest: u64,
    /// El último atendido.
    done: u64,
    shown: Option<Arc<Shown>>,
    /// Por qué no salió el último, y las familias que sí hay.
    error: Option<(String, Vec<String>)>,
    closed: bool,
}

#[derive(Default)]
struct Shared {
    inner: Mutex<Inner>,
    changed: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|it| it.into_inner())
    }

    fn sleep<'a>(&self, inner: MutexGuard<'a, Inner>) -> MutexGuard<'a, Inner> {
        let woken = self.changed.wait(inner);
        woken.unwrap_or_else(|it| it.into_inner())
    }

    fn superseded(&self, number: u64) -> bool {
        let inner = self.lock();
        inner.closed || inner.latest != number
    }
}

type Told = Arc<Mutex<Option<Box<dyn Fn() + Send>>>>;

pub(crate) struct Explorer {
    shared: Arc<Shared>,
    told: Told,
}

impl Explorer {
    pub fn new() -> Self {
        let shared = Arc::new(Shared::default());
        let told = Told::default();
        {
            let (shared, told) = (shared.clone(), told.clone());
            std::thread::spawn(move || run(&shared, &told));
        }
        Self { shared, told }
    }

    pub fn on_change(&self, told: Box<dyn Fn() + Send>) {
        *self.told.lock().unwrap_or_else(|it| it.into_inner()) = Some(told);
    }

    /// Calcula `job`; lo anterior que no haya salido ya no saldrá.
    pub fn ask(&self, job: Job) {
        let mut inner = self.shared.lock();
        inner.latest += 1;
        // Las filas de otro texto no se enseñan mientras tanto.
        let other = |shown: &Arc<Shown>| shown.target != (job.opened, job.target.clone());
        if inner.shown.as_ref().is_some_and(other) {
            inner.shown = None;
        }
        inner.job = Some(Arc::new(job));
        inner.error = None;
        self.shared.changed.notify_all();
    }

    /// No hay nada que calcular y lo calculado tampoco vale.
    pub fn stop(&self) {
        let mut inner = self.shared.lock();
        inner.latest += 1;
        inner.job = None;
        inner.shown = None;
        inner.error = None;
        self.shared.changed.notify_all();
    }

    /// La tabla de lo último pedido.
    pub fn table(&self) -> Table {
        let inner = self.shared.lock();
        if inner.job.is_none() {
            return Table::default();
        }
        let shown = inner.shown.as_ref().map(|shown| shown.table.clone());
        let mut table = shown.unwrap_or_default();
        if inner.done != inner.latest {
            table.state = TableState::Computing;
        } else if let Some((message, families)) = &inner.error {
            table = Table {
                state: TableState::Error,
                message: Some(message.clone()),
                families: families.clone(),
                revision: inner.latest,
                ..Table::default()
            };
        }
        table
    }

    pub fn rows(&self, range: Range<usize>) -> Vec<TableRow> {
        let shown = self.shared.lock().shown.clone();
        let Some(shown) = shown else {
            return Vec::new();
        };
        let end = range.end.min(shown.len());
        (range.start.min(end)..end)
            .map(|at| shown.row(at))
            .collect()
    }

    /// El pedido del que hay un resultado al día.
    pub fn current(&self) -> Option<Arc<Job>> {
        let inner = self.shared.lock();
        let done = inner.done == inner.latest && inner.error.is_none();
        inner.job.clone().filter(|_| done)
    }

    /// Espera a lo último pedido.
    pub fn wait(&self) {
        let mut inner = self.shared.lock();
        while inner.job.is_some() && inner.done != inner.latest {
            inner = self.shared.sleep(inner);
        }
    }
}

impl Drop for Explorer {
    fn drop(&mut self) {
        self.shared.lock().closed = true;
        self.shared.changed.notify_all();
    }
}

/// Lo que sale de un pedido.
enum Done {
    Shown(Box<Shown>),
    Failed(String, Vec<String>),
}

fn run(shared: &Shared, told: &Told) {
    // A lo sumo dos textos, los del último pedido.
    let mut texts: Vec<Arc<Text>> = Vec::new();
    loop {
        let (number, job) = {
            let mut inner = shared.lock();
            loop {
                if inner.closed {
                    return;
                }
                match &inner.job {
                    Some(job) if inner.done != inner.latest => break (inner.latest, job.clone()),
                    // Sin pedido no se guarda nada en memoria.
                    None => texts.clear(),
                    Some(_) => {}
                }
                inner = shared.sleep(inner);
            }
        };
        let computed = catch_unwind(AssertUnwindSafe(|| {
            compute(shared, number, &job, &mut texts)
        }));
        let computed = computed.unwrap_or_else(|_| {
            texts.clear();
            Some(Done::Failed("el cálculo ha fallado".to_owned(), Vec::new()))
        });
        let Some(computed) = computed else {
            continue;
        };
        {
            let mut inner = shared.lock();
            if inner.latest != number {
                continue;
            }
            match computed {
                Done::Shown(mut found) => {
                    found.table.revision = number;
                    inner.shown = Some(Arc::from(found));
                }
                Done::Failed(error, families) => {
                    inner.shown = None;
                    inner.error = Some((error, families));
                }
            }
            inner.done = number;
            shared.changed.notify_all();
        }
        if let Some(told) = told.lock().unwrap_or_else(|it| it.into_inner()).as_ref() {
            told();
        }
    }
}

/// El texto pedido, cargado una vez.
fn text(job: &Job, target: &Target, texts: &mut Vec<Arc<Text>>) -> Result<Arc<Text>, String> {
    let same = |text: &&Arc<Text>| text.opened == job.opened && text.target == *target;
    if let Some(found) = texts.iter().find(same) {
        return Ok(found.clone());
    }
    let loaded = Arc::new(Text::load(job, target)?);
    texts.push(loaded.clone());
    Ok(loaded)
}

/// `None` si por el camino ha llegado otro pedido.
fn compute(shared: &Shared, number: u64, job: &Job, texts: &mut Vec<Arc<Text>>) -> Option<Done> {
    let compare = job.request.compare.as_ref();
    let asked = |it: &Target| *it == job.target || Some(it) == compare;
    texts.retain(|text| text.opened == job.opened && asked(&text.target));
    let failed = |error| Some(Done::Failed(error, Vec::new()));
    let a = match text(job, &job.target, texts) {
        Ok(loaded) => loaded,
        Err(error) => return failed(error),
    };
    if shared.superseded(number) {
        return None;
    }
    let b = match compare.map(|b| text(job, b, texts)) {
        Some(Ok(loaded)) => Some(loaded),
        Some(Err(error)) => return failed(error),
        None => None,
    };
    if shared.superseded(number) {
        return None;
    }
    let b = b.as_deref();
    Some(match shown(job, &a, b) {
        Ok(found) => Done::Shown(Box::new(found)),
        Err(error) => Done::Failed(error, families(&a, b)),
    })
}
