/** Las órdenes de `ventana/app` y lo que devuelven (tipos de `zka-editor`). */

import type { Elegido, Opcion } from "./eleccion.ts";
import { invoke } from "@tauri-apps/api/core";
import type { InvokeArgs } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { cola } from "./cola.ts";
import type { Dedo } from "./colores.ts";
import type { Letra } from "./letra.ts";
import type { Avance, Eleccion, Fuentes, Peticion } from "./importacion.ts";

export type Level = "plain" | "shift" | "altgr" | "shift-altgr";
export const LEVELS: readonly Level[] = ["plain", "shift", "altgr", "shift-altgr"];
/** Qué pulsaciones se miran en la vista por carga. */
export type LoadScope = "all" | "visible";
export type LegendKind = "text" | "label" | "dead" | "function" | "empty";

export interface FingerView {
  code: Dedo;
  name: string;
}
export interface KeyRepeat {
  places: number;
  in_use: boolean | null;
  new: boolean;
}
export interface KeyView {
  id: string;
  x: number;
  y: number;
  w: number;
  h: number;
  angle: number;
  extra: [number, number, number, number] | null;
  label: string;
  kind: LegendKind;
  implicit: boolean;
  finger: FingerView | null;
  shared_thumb: boolean;
  rests: Dedo[];
  repeated: KeyRepeat | null;
  /** Lo que cuesta pulsarla; `null` sin dedo o sin reposo. */
  effort: { text: string; ratio: number; heat: number } | null;
  load: { text: string; ratio: number; heat: number } | null;
}
export interface Place {
  key: string;
  layer: string | null;
  level: Level;
}
export interface Repeat {
  grapheme: string;
  sentence: string;
  new: boolean;
  places: Place[];
  in_use: string | null;
}
export interface View {
  has_numpad: boolean;
  name: string;
  path: string | null;
  bounds: [number, number, number, number];
  layers: string[];
  layer: string | null;
  level: Level;
  keys: KeyView[];
  dirty: boolean;
  can_undo: boolean;
  can_redo: boolean;
  repeated: Repeat[];
  load_current: boolean;
  scale: string[];
  effort_scale: string[];
  effort_title: string;
  effort_missing: string | null;
  visible_note: string | null;
  warning: string | null;
}
export interface LevelDetail {
  level: Level;
  label: string;
  kind: LegendKind;
  origin: "explicit" | "implicit" | "silenced" | "empty";
  value: string | null;
}
export interface KeyDetail {
  id: string;
  finger: FingerView | null;
  shared_thumb: boolean;
  rests: Dedo[];
  levels: LevelDetail[];
  repeated: string[];
}
export interface Figure {
  id: string;
  name: string;
  sentence: string;
  value: string;
  delta: string | null;
}
export interface Load extends Figure {
  ratio: number;
  heat: number;
}
export interface Section {
  /** Cuál es: `metrics`, `coverage`… */
  id: string;
  title: string;
  notes: string[];
  rows: string[][];
  headed: boolean;
  explained: [string, string][];
}
export interface Results {
  state: "no_project" | "no_text" | "computing" | "current" | "error";
  message: string | null;
  label: string | null;
  main: Figure[];
  fingers: Load[];
  hands: Load[];
  sections: Section[];
  sections_current: boolean;
  warning: string | null;
}
export interface ProfileChoice {
  id: string;
  name: string;
}

/** Los perfiles de esfuerzo que hay y el que está en uso. */
export interface Profiles {
  chosen: string;
  factory: ProfileChoice[];
  own: ProfileChoice[];
  about: string;
  damaged: string[];
}

export interface Draft {
  formula: string;
  values: Record<string, string>;
}
export interface ProfileSheet {
  id: string;
  name: string;
  factory: boolean;
  in_use: boolean;
  about: string;
  formulas: ProfileChoice[];
  draft: Draft;
}
export interface Checked {
  errors: Record<string, string>;
  words: string;
  example: string | null;
}

export interface Options {
  scope: "text" | "alphabetic";
  thumbs: "include" | "exclude";
  shift: "opposite" | "left" | "right";
  caps_lock: boolean;
  numpad: boolean;
  /** Desde qué separación hay LSB, en centésimas de u. */
  lsb: number;
}
export interface Target {
  kind: "corpus" | "composite" | "external";
  name: string;
  version: number;
  label: string;
}
export interface Project {
  path: string;
  targets: Target[];
}
export interface Problem {
  kind: "refused" | "changed" | "missing" | "exists" | "needs_path" | "outdated" | "interrupted";
  message: string;
}
export interface Recent {
  keyboard: string | null;
  project: string | null;
}
/** Una copia de recuperación que se ofrece. */
export interface Recovery {
  id: string;
  modified: number;
  name: string;
  path: string | null;
}
export interface Offer {
  copies: Recovery[];
  unreadable: string[];
}
export interface Start {
  fingers: FingerView[];
  font: Letra;
  recovery: Offer;
}
/** Una opción de «Nuevo teclado…». */
export interface OptionView extends Opcion {
  title: string;
  /** El nombre en la consola, si dice algo que el título no. */
  hint: string | null;
  group: string;
  chosen: boolean;
  /** Por qué no se puede elegir con lo demás. */
  refusal: string | null;
}
export interface OptionGroup {
  title: string;
  options: OptionView[];
}
export interface Chooser {
  choice: Elegido;
  line: string;
  shapes: OptionGroup[];
  sizes: OptionGroup[];
  letters: OptionGroup[];
  found: OptionView[] | null;
  unplaced: string | null;
  preview: { name: string; bounds: [number, number, number, number]; keys: KeyView[] };
  changed: string | null;
}
export type Fn = "shift" | "altgr" | "caps" | "enter" | { layer: string };
type Slot = { key: string; layer: string | null; level: Level };
export type Edit =
  | { swap: { one: string; other: string; layer: string | null; only: Level | null } }
  | { set_text: Slot & { text: string } }
  | { set_dead: Slot & { mark: string } }
  | { set_function: Slot & { function: Fn } }
  | { set_label: Slot & { label: string } }
  | { clear: Slot }
  | { set_finger: { key: string; finger: Dedo | null; rest: boolean; shared: boolean } }
  | { set_rest: { key: string; finger: Dedo } };
export type Export =
  | { kle: { layer: string | null } }
  | { svg: { layer: string | null; fingers: boolean } }
  | { load_svg: { layer: string | null; level: Level | null } }
  | { effort_svg: { layer: string | null } }
  | { png: number[] };

/** Las columnas del explorador. */
export type Column = "pattern" | "count" | "share" | "per_hundred" | "share_a" | "share_b" | "difference";
export interface TableRequest {
  family: string;
  compare: Target | null;
  search: string;
  invisible: boolean;
  column: Column;
  ascending: boolean;
  decimals: number;
}
/** La tabla sin sus filas. */
export interface Table {
  state: "no_project" | "no_text" | "not_asked" | "computing" | "current" | "error";
  message: string | null;
  revision: number;
  label: string | null;
  compared: string | null;
  family: string;
  families: string[];
  columns: Column[];
  sorted: Column;
  ascending: boolean;
  windows: string | null;
  distinct: number | null;
  total: number;
  notes: string[];
}
export interface TableRow {
  pattern: string;
  cells: string[];
}
export interface TableExport {
  what: "view" | "all";
  format: "csv" | "tsv" | "html";
}

/** Cómo sale una orden hacia Rust. */
export type Invoca = <T>(orden: string, datos?: InvokeArgs) => Promise<T>;

/** Todo lo que cambia o depende de la sesión sale por una sola cola. */
export function creaApi(directo: Invoca) {
  const enOrden = cola();
  const invoke: Invoca = <T>(orden: string, datos?: InvokeArgs) => enOrden(() => directo<T>(orden, datos));
  return {
    start: () => invoke<Start>("start"),
    setFont: (font: Letra) => invoke<void>("set_font", { font }),
    view: (layer: string | null, level: Level, scope: LoadScope = "all") => invoke<View>("view", { layer, level, scope }),
    key: (id: string, layer: string | null) => invoke<KeyDetail>("key", { id, layer }),
    results: () => invoke<Results>("results"),
    edit: (edit: Edit) => invoke<void>("edit", { edit }),
    undo: () => invoke<boolean>("undo"),
    redo: () => invoke<boolean>("redo"),
    newKeyboard: (choice: Elegido) => invoke<string[]>("new_keyboard", { choice }),
    // Fuera de la cola: no depende del teclado abierto ni hace esperar.
    chooser: (choice: Elegido | null, pick: Opcion | null, search: string) => directo<Chooser>("chooser", { choice, pick, search }),
    currentChoice: () => invoke<Elegido | null>("current_choice"),
    openFile: () => invoke<string[] | null>("open_file"),
    openRecent: () => invoke<string[]>("open_recent"),
    recent: () => invoke<Recent>("recent"),
    forgetRecent: () => invoke<void>("forget_recent"),
    save: (overChanges: boolean) => invoke<void>("save", { overChanges }),
    saveAs: () => invoke<boolean>("save_as"),
    export: (what: Export) => invoke<string[] | null>("export", { what }),
    svg: (layer: string | null, fingers: boolean) => invoke<string>("svg", { layer, fingers }),
    openProject: () => invoke<Project | null>("open_project"),
    openRecentProject: () => invoke<Project>("open_recent_project"),
    closeProject: () => invoke<void>("close_project"),
    choose: (target: Target | null) => invoke<void>("choose", { target }),
    profiles: () => invoke<Profiles>("profiles"),
    useProfile: (name: string) => invoke<void>("use_profile", { name }),
    rereadProfile: () => invoke<string[]>("reread_profile"),
    profileSheet: (id: string) => invoke<ProfileSheet>("profile_sheet", { id }),
    checkProfile: (id: string, draft: Draft) => invoke<Checked>("check_profile", { id, draft }),
    saveProfile: (id: string, draft: Draft, seen: Draft | null) => invoke<void>("save_profile", { id, draft, seen }),
    copyProfile: (id: string, name: string) => invoke<string>("copy_profile", { id, name }),
    renameProfile: (id: string, name: string) => invoke<string>("rename_profile", { id, name }),
    resetProfile: (id: string) => invoke<void>("reset_profile", { id }),
    deleteProfile: (id: string) => invoke<string[]>("delete_profile", { id }),
    setOptions: (options: Options) => invoke<void>("set_options", { options }),
    showAll: (show: boolean) => invoke<void>("show_all", { show }),
    svgEffort: (layer: string | null) => invoke<string>("svg_effort", { layer }),
    svgLoad: (layer: string | null, level: Level | null) => invoke<string>("svg_load", { layer, level }),
    explore: (request: TableRequest) => invoke<void>("explore", { request }),
    table: () => invoke<Table>("table"),
    rows: (from: number, to: number) => invoke<{ revision: number; filas: TableRow[] }>("rows", { from, to }),
    exportTable: (asked: TableExport) => invoke<string[] | null>("export_table", { asked }),
    pickImportFiles: () => invoke<Fuentes | null>("pick_import_files"),
    pickImportFolder: () => invoke<Fuentes | null>("pick_import_folder"),
    pickImportProject: (existing: boolean) => invoke<Eleccion | null>("pick_import_project", { existing }),
    importStart: (request: Peticion) => invoke<number>("import_start", { request }),
    importProgress: () => invoke<Avance>("import_progress"),
    recoverProject: (open: boolean) => invoke<Project | null>("recover_project", { open }),
    /** Cancela y espera a que acabe; `true` si ya se había guardado. */
    stopImport: () => invoke<boolean>("stop_import"),
    importCorpora: (project: number) => invoke<Target[]>("import_corpora", { project }),
    cancelImport: () => invoke<boolean>("cancel_import"),
    recover: (id: string) => invoke<void>("recover", { id }),
    discardRecovery: (id: string) => invoke<void>("discard_recovery", { id }),
    quit: (discard: boolean) => invoke<void>("quit", { discard }),
    ready: () => invoke<void>("ready"),
    // Fuera de la cola: hay que contestar aunque una orden tarde.
    closeAck: (id: number) => directo<void>("close_ack", { id }),
    onChanged: (told: () => void) => listen("changed", told),
    onCloseRequested: (told: (id: number) => void) => listen<number>("close-requested", (event) => told(event.payload)),
  };
}

export type Api = ReturnType<typeof creaApi>;
export const api: Api = creaApi(invoke);
