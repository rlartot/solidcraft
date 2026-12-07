//! Revisions window: the open design's in-file saves.
//!
//! File view, the File menu, and `ui.start` of `doc.revisions` open it. `engine.execute` of
//! `doc.revisions` still returns the JSON list and does not open this window. This is not the
//! feature timeline. Restore and Open read-only call `doc.restore`. A snapshot is the parametric
//! model at that save. Keeping one is off until Preferences turns it on. The default then is
//! the newest 16 revisions, within 128 MB.

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::{Value, json};
use solidcraft_engine::cmd::revision_visual::{self, Which};
use solidcraft_engine::doc::document_history::{DocumentHistory, RevisionHistoryOptions};

use crate::SolveApp;
use crate::ui_kit::BackingTooltipExt as _;
use solidcraft_theme::Tokens;
use solidcraft_ui_text as i18n;

/// Open window state. Absent means the window is closed.
pub struct RevisionsPanel {
    selected: Option<u64>,
    error: Option<String>,
    /// Each revision's picture, drawn once and kept in memory while the window is open (not in the
    /// design file). `None`: nothing to draw, or no stored model.
    pictures: HashMap<u64, Option<Arc<crate::ui_kit::PreviewTextures>>>,
    /// The picture being drawn beside the window thread: its revision and where it will arrive.
    /// One at a time, so a long history does not start a thread each.
    picture_job: Option<(u64, PictureJob)>,
    /// The selected revision laid over the working model, while Compare is on.
    compare: Option<Compared>,
}

/// One revision laid over the working model: its picture, what changed, and the pieces the
/// viewport lays over the model.
pub(crate) struct Compared {
    /// The comparison computing beside the window thread; `None` once it has arrived.
    job: Option<CompareJob>,
    from: u64,
    /// The working model it was compared with (its document's address): a later edit compares again.
    doc: usize,
    picture: Option<Arc<crate::ui_kit::PreviewTextures>>,
    added: f64,
    removed: f64,
    changes: Vec<(String, &'static str)>,
    warnings: Vec<String>,
    error: Option<String>,
    ghost: Arc<Vec<GhostMesh>>,
    show_3d: bool,
}

type PictureJob = std::sync::mpsc::Receiver<Option<solidcraft_engine::thumbnail::Picture>>;
type CompareJob = std::sync::mpsc::Receiver<Result<(revision_visual::Overlay, Option<solidcraft_engine::thumbnail::Picture>), String>>;

/// Run `work` on a thread of its own and return where its result arrives. The web build has no
/// threads: it runs `work` at once.
fn beside<T: Send + 'static>(name: &str, work: impl FnOnce() -> T + Send + 'static) -> std::sync::mpsc::Receiver<T> {
    let (tx, rx) = std::sync::mpsc::channel();
    let job = move || {
        let _ = tx.send(work());
    };
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = name;
        // No thread to compute on: the receiver then reports a closed channel, which the
        // caller draws as a picture that could not be made.
        let _ = std::thread::Builder::new().name(name.into()).spawn(job);
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = name;
        job();
    }
    rx
}

/// One added (green) or removed (red) piece, drawn see-through over the model.
pub(crate) struct GhostMesh {
    key: u64,
    tris: Arc<crate::gpu::SharedTris>,
    color: egui::Color32,
    /// Its sharp edges, drawn in its solid colour: an added piece's faces lie on the model's own.
    edges: Vec<Vec<solidcore_record::Vec3>>,
    edge_color: egui::Color32,
}

const THUMB_SIZE: egui::Vec2 = egui::vec2(112.0, 84.0);
const COMPARE_SIZE: egui::Vec2 = egui::vec2(360.0, 270.0);

/// One revision row. Snapshots stay in the session's save history; this only keeps what the row
/// draws.
struct Row {
    revision: u64,
    format_version: u32,
    action: String,
    has_snapshot: bool,
    /// 0 is the newest entry.
    rank: usize,
    feature_count: Option<usize>,
    /// Feature names, filled for the selected row only.
    features: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SnapshotState {
    Restorable,
    /// A save whose model was pruned, or never stored.
    Dropped,
    /// An `opened` entry from a file that predates snapshots.
    OlderFile,
}

/// Open the window. A second open leaves the current selection in place.
pub fn open(app: &mut SolveApp) {
    if app.revisions.is_none() {
        app.revisions = Some(RevisionsPanel { selected: None, error: None, pictures: HashMap::new(), picture_job: None, compare: None });
    }
}

/// Draw the window when it is open.
pub fn show(app: &mut SolveApp, ctx: &egui::Context) {
    if app.revisions.is_none() {
        return;
    }
    let selected = app.revisions.as_ref().and_then(|panel| panel.selected);
    let history = &app.session.document_history;
    let rows = rows_of(history, selected);
    let save_count = history.revision;
    let format_version = history.format_version;
    let readonly = app.session.revision_view;
    let limits = app.session.revision_limits;
    let Some(mut state) = app.revisions.take() else { return };
    if state.selected.is_some_and(|revision| !rows.iter().any(|row| row.revision == revision)) {
        state.selected = None;
    }

    // A picture arrived: make its texture here, on the window thread.
    if let Some((revision, job)) = state.picture_job.take() {
        match job.try_recv() {
            Ok(picture) => {
                let textures = picture
                    .map(|p| Arc::new(crate::ui_kit::PreviewTextures::load(ctx, &format!("sc_revision_{revision}"), crate::home::preview_image(&p))));
                state.pictures.insert(revision, textures);
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => state.picture_job = Some((revision, job)),
            // The thread ended without an answer: nothing to draw for this revision.
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                state.pictures.insert(revision, None);
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }
    // One missing picture at a time, computed beside the window so it opens at once and fills in.
    if state.picture_job.is_none()
        && let Some(row) = rows.iter().rev().find(|row| row.has_snapshot && !state.pictures.contains_key(&row.revision))
    {
        let ahead = app.session.ahead();
        let revision = row.revision;
        state.picture_job =
            Some((revision, beside("revision picture", move || revision_visual::revision_picture(ahead.session(), Which::Revision(revision)).ok())));
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }
    // The comparison arrived: make its textures and pieces here.
    if let Some(compare) = &mut state.compare
        && let Some(job) = compare.job.take()
    {
        match job.try_recv() {
            Ok(result) => finish_compare(compare, ctx, result),
            Err(std::sync::mpsc::TryRecvError::Empty) => compare.job = Some(job),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => compare.error = Some(i18n::tr("ui.revisions.compare_failed").to_string()),
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }
    let doc = Arc::as_ptr(&app.session.doc) as usize;
    if let Some(compare) = &state.compare
        && compare.doc != doc
        && app.session.revision_view.is_none()
    {
        let (from, show_3d) = (compare.from, compare.show_3d);
        state.compare = Some(compared(app, from, show_3d));
    }

    let mut action: Option<&'static str> = None;
    let mut compare_clicked = false;
    let title = app.tr("ui.revisions.title");
    // One and a half cards, the kit window default. Another command closes this window, so it
    // is not on screen beside a command dialog.
    let closed =
        crate::ui_kit::Window::new(egui::Id::unique("sc_revisions"), "restore", title).cards(2.0).show_body(ctx, |ui| {
            draw_header(ui, save_count, format_version, &rows, readonly, limits);
            ui.add_space(4.0);
            if rows.is_empty() {
                ui.label(i18n::tr("ui.revisions.empty"));
            } else {
                egui::ScrollArea::vertical().max_height(420.0).auto_shrink([false, true]).show(ui, |ui| {
                    draw_rows(ui, &mut state, &rows, limits.max_versions);
                });
            }
            if let Some(compare) = &mut state.compare {
                ui.separator();
                draw_compare(ui, compare);
            }
            if let Some(error) = &state.error {
                ui.add_space(4.0);
                ui.label(egui::RichText::new(error).color(Tokens::get().error));
            }
            ui.separator();
            let can_restore = rows.iter().any(|row| state.selected == Some(row.revision) && row.has_snapshot);
            let restore_tip = if state.selected.is_none() {
                i18n::tr("ui.revisions.select_first")
            } else if can_restore {
                i18n::tr("ui.revisions.restore_tip")
            } else {
                i18n::tr("ui.revisions.no_model")
            };
            let readonly_tip = if can_restore { i18n::tr("ui.revisions.readonly_tip") } else { restore_tip };
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let restore = crate::ui_kit::button(ui, i18n::tr("ui.revisions.restore"), crate::ui_kit::Button::Enabled(can_restore))
                        .backing_on_hover_text(restore_tip);
                    crate::scenario::publish_handle("revisions:restore", restore.rect.center());
                    if restore.clicked() {
                        action = Some("working");
                    }
                    let readonly = crate::ui_kit::button(ui, i18n::tr("ui.revisions.open_readonly"), crate::ui_kit::Button::Enabled(can_restore))
                        .backing_on_hover_text(readonly_tip);
                    crate::scenario::publish_handle("revisions:readonly", readonly.rect.center());
                    if readonly.clicked() {
                        action = Some("readonly");
                    }
                    let comparing = state.compare.as_ref().is_some_and(|c| Some(c.from) == state.selected);
                    let label = if comparing { i18n::tr("ui.revisions.compare_off") } else { i18n::tr("ui.revisions.compare") };
                    let compare = crate::ui_kit::button(ui, label, crate::ui_kit::Button::Enabled(can_restore))
                        .backing_on_hover_text(if can_restore { i18n::tr("ui.revisions.compare_tip") } else { restore_tip });
                    crate::scenario::publish_handle("revisions:compare", compare.rect.center());
                    if compare.clicked() {
                        compare_clicked = true;
                    }
                });
            });
        });

    if compare_clicked && let Some(revision) = state.selected {
        let comparing = state.compare.as_ref().is_some_and(|c| c.from == revision);
        state.compare = (!comparing).then(|| compared(app, revision, true));
    }
    if let Some(mode) = action
        && let Some(revision) = state.selected
    {
        match restore_revision(app, revision, mode) {
            Ok(()) => state.error = None,
            Err(error) => {
                app.set_status(error.clone(), true);
                state.error = Some(error);
            }
        }
    }
    if !closed {
        app.revisions = Some(state);
    }
}

fn draw_header(ui: &mut egui::Ui, save_count: u64, format_version: u32, rows: &[Row], readonly: Option<u64>, limits: RevisionHistoryOptions) {
    let t = Tokens::get();
    let count = save_count.to_string();
    ui.label(i18n::format("ui.revisions.save_count", &[("count", &count)]));
    let version = format_version.to_string();
    ui.label(egui::RichText::new(i18n::format("ui.revisions.format", &[("version", &version)])).small().color(t.text_dim));
    if limits.enabled {
        let kept = limits.max_versions.to_string();
        ui.label(egui::RichText::new(i18n::format("ui.revisions.cap", &[("count", &kept)])).small().color(t.text_dim));
        let megabytes = (limits.max_bytes >> 20).to_string();
        ui.label(egui::RichText::new(i18n::format("ui.revisions.cap_size", &[("megabytes", &megabytes)])).small().color(t.text_dim));
    } else {
        ui.label(egui::RichText::new(i18n::tr("ui.revisions.cap_off")).small().color(t.text_dim));
    }
    if !rows.is_empty() {
        let considered = rows.iter().filter(|row| row.rank < limits.max_versions).count();
        let restorable = rows.iter().filter(|row| row.rank < limits.max_versions && row.has_snapshot).count();
        let kept = restorable.to_string();
        let considered = considered.to_string();
        ui.label(i18n::format("ui.revisions.restorable", &[("kept", &kept), ("considered", &considered)]));
        ui.label(egui::RichText::new(i18n::tr("ui.revisions.oldest")).small().color(t.text_dim));
    }
    if let Some(revision) = readonly {
        let revision = revision.to_string();
        // The whole sentence: it says how to get back to editing.
        ui.add(egui::Label::new(i18n::format("ui.revisions.readonly", &[("revision", &revision)])).wrap());
    }
}

fn draw_rows(ui: &mut egui::Ui, state: &mut RevisionsPanel, rows: &[Row], max_versions: usize) {
    let t = Tokens::get();
    for row in rows {
        let selected = state.selected == Some(row.revision);
        let state_kind = snapshot_state(&row.action, row.has_snapshot);
        let status = status_text(state_kind, row.rank, max_versions);
        let revision = row.revision.to_string();
        let background = ui.painter().add(egui::Shape::Noop);
        let inner = ui.vertical(|ui| {
            // The row's highlight and click target span the window, not just its text.
            ui.set_width(ui.available_width());
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                let (thumb, _) = ui.allocate_exact_size(THUMB_SIZE, egui::Sense::hover());
                let art = state.pictures.get(&row.revision).and_then(|p| p.as_ref()).map(|p| p.art());
                crate::ui_kit::file_preview(
                    ui,
                    ui.scope_id().with(("revision-thumb", row.revision)),
                    thumb,
                    art,
                    false,
                    if row.has_snapshot { 1.0 } else { 0.4 },
                );
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    let label = i18n::format("ui.revisions.row", &[("revision", &revision)]);
                    ui.label(egui::RichText::new(label).strong());
                    let version = row.format_version.to_string();
                    let action = action_label(&row.action);
                    ui.label(
                        egui::RichText::new(i18n::format(
                            "ui.revisions.meta",
                            &[("revision", &revision), ("action", &action), ("version", &version)],
                        ))
                        .small()
                        .color(t.text_dim),
                    );
                    ui.label(egui::RichText::new(status).small().color(status_color(state_kind, t)));
                    if selected && let Some(total) = row.feature_count {
                        ui.label(feature_line(total));
                        for name in &row.features {
                            ui.label(egui::RichText::new(name).small());
                        }
                        if row.features.len() < total {
                            let more = (total - row.features.len()).to_string();
                            ui.label(egui::RichText::new(i18n::format("ui.revisions.features.more", &[("count", &more)])).small().color(t.text_dim));
                        }
                    }
                });
                ui.add_space(6.0);
            });
            ui.add_space(6.0);
        });
        let rect = inner.response.rect;
        let fill = if selected { t.hover } else { egui::Color32::TRANSPARENT };
        ui.painter().set(background, egui::epaint::RectShape::filled(rect, 4u8, fill));
        let response = ui.interact(rect, ui.scope_id().with(("revision-row", row.revision)), egui::Sense::click());
        crate::scenario::publish_handle(&format!("revisions:{}", row.revision), response.rect.center());
        if response.clicked() {
            state.selected = Some(row.revision);
            state.error = None;
        }
        ui.add_space(2.0);
    }
}

/// Start laying revision `from` over the working model, beside the window thread.
fn compared(app: &SolveApp, from: u64, show_3d: bool) -> Compared {
    let doc = Arc::as_ptr(&app.session.doc) as usize;
    let ahead = app.session.ahead();
    let job = beside("revision compare", move || {
        revision_visual::overlay_of(ahead.session(), Which::Revision(from), Which::Current).map_err(|e| e.to_string())
    });
    Compared {
        job: Some(job),
        from,
        doc,
        picture: None,
        added: 0.0,
        removed: 0.0,
        changes: Vec::new(),
        warnings: Vec::new(),
        error: None,
        ghost: Arc::new(Vec::new()),
        show_3d,
    }
}

/// Take the comparison's result into `out`: textures and viewport pieces, made on the window thread.
fn finish_compare(
    out: &mut Compared,
    ctx: &egui::Context,
    result: Result<(revision_visual::Overlay, Option<solidcraft_engine::thumbnail::Picture>), String>,
) {
    let from = out.from;
    match result {
        Ok((overlay, picture)) => {
            out.picture = picture
                .map(|p| Arc::new(crate::ui_kit::PreviewTextures::load(ctx, &format!("sc_revision_compare_{from}"), crate::home::preview_image(&p))));
            out.added = overlay.bodies.iter().map(|b| b.added_mm3).sum();
            out.removed = overlay.bodies.iter().map(|b| b.removed_mm3).sum();
            out.changes = overlay.bodies.iter().filter(|b| b.status != "same").map(|b| (b.name.clone(), b.status)).collect();
            out.warnings = overlay.warnings;
            let ghost = overlay
                .ghost
                .iter()
                .map(|(mesh, rgb)| {
                    let tris = crate::viewport::build_shared_tris(mesh, None);
                    let alpha = if *rgb == revision_visual::ADDED { 0.55 } else { 0.45 };
                    let edges = mesh.edges.iter().enumerate().filter(|(i, _)| mesh.shaded_edge_visible(*i)).map(|(_, e)| e.clone()).collect();
                    let solid = egui::Color32::from_rgb(rgb.0, rgb.1, rgb.2);
                    GhostMesh { key: Arc::as_ptr(&tris) as usize as u64, tris, color: solid.gamma_multiply(alpha), edges, edge_color: solid }
                })
                .filter(|g| !g.tris.indices.is_empty())
                .collect();
            out.ghost = Arc::new(ghost);
        }
        Err(e) => out.error = Some(e),
    }
}

fn draw_compare(ui: &mut egui::Ui, compare: &mut Compared) {
    let t = Tokens::get();
    let from = compare.from.to_string();
    ui.label(egui::RichText::new(i18n::format("ui.revisions.compare_title", &[("revision", &from)])).strong());
    if let Some(error) = &compare.error {
        ui.label(egui::RichText::new(error).color(t.error));
        return;
    }
    if compare.job.is_some() {
        ui.label(egui::RichText::new(i18n::tr("ui.revisions.compare_computing")).small().color(t.text_dim));
        return;
    }
    let (rect, _) = ui.allocate_exact_size(COMPARE_SIZE, egui::Sense::hover());
    crate::ui_kit::file_preview(
        ui,
        ui.scope_id().with(("revision-compare", compare.from)),
        rect,
        compare.picture.as_ref().map(|p| p.art()),
        false,
        1.0,
    );
    let swatch = |ui: &mut egui::Ui, color: egui::Color32, text: String| {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
            ui.painter().rect_filled(r, 2u8, color);
            ui.label(text);
        });
    };
    let [ar, ag, ab] = [revision_visual::ADDED.0, revision_visual::ADDED.1, revision_visual::ADDED.2];
    let [rr, rg, rb] = [revision_visual::REMOVED.0, revision_visual::REMOVED.1, revision_visual::REMOVED.2];
    let mm3 = |v: f64| format!("{v:.0}");
    swatch(ui, egui::Color32::from_rgb(ar, ag, ab), i18n::format("ui.revisions.compare_added", &[("volume", &mm3(compare.added))]));
    swatch(ui, egui::Color32::from_rgb(rr, rg, rb), i18n::format("ui.revisions.compare_removed", &[("volume", &mm3(compare.removed))]));
    if compare.changes.is_empty() {
        ui.label(egui::RichText::new(i18n::tr("ui.revisions.compare_same")).small().color(t.text_dim));
    }
    for (name, status) in &compare.changes {
        let key = match *status {
            "added" => "ui.revisions.compare_body_added",
            "removed" => "ui.revisions.compare_body_removed",
            _ => "ui.revisions.compare_body_changed",
        };
        ui.label(egui::RichText::new(i18n::format(key, &[("name", name)])).small());
    }
    for warning in &compare.warnings {
        ui.label(egui::RichText::new(warning).small().color(t.text_dim));
    }
    let mut show = compare.show_3d;
    if ui.checkbox(&mut show, i18n::tr("ui.revisions.compare_3d")).changed() {
        compare.show_3d = show;
    }
}

/// The compared revision's added and removed pieces, laid see-through over the model.
pub(crate) fn draw_ghost(app: &SolveApp, sc: &mut crate::gpu::GpuScene) {
    let Some(compare) = app.revisions.as_ref().and_then(|p| p.compare.as_ref()).filter(|c| c.show_3d) else { return };
    const IDENTITY: [[f32; 4]; 3] = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];
    sc.instanced.reserve(compare.ghost.len());
    for ghost in compare.ghost.iter() {
        let col = sc.color(crate::viewport::c4(ghost.color));
        let mut inst = crate::gpu::InstancedMesh {
            key: ghost.key,
            tris: ghost.tris.clone(),
            instances: Vec::with_capacity(crate::gpu::INSTANCE_SIZE),
            look: crate::gpu::InstanceLook::Faded,
            levels: Vec::new(),
            closed: false,
            edges: None,
        };
        inst.place(IDENTITY, col);
        sc.instanced.push(inst);
        let edge = sc.color(crate::viewport::c4(ghost.edge_color));
        for line in &ghost.edges {
            for w in line.windows(2) {
                if let (Some(a), Some(b)) = (w.first(), w.get(1)) {
                    sc.line(a.to_f32(), b.to_f32(), edge, 2.6, true);
                }
            }
        }
    }
}

/// What the scene key needs of the comparison: the pieces shown (0: none).
pub(crate) fn scene_key(app: &SolveApp) -> usize {
    app.revisions.as_ref().and_then(|p| p.compare.as_ref()).filter(|c| c.show_3d).map_or(0, |c| Arc::as_ptr(&c.ghost) as usize)
}

fn restore_revision(app: &mut SolveApp, revision: u64, mode: &str) -> Result<(), String> {
    app.run("doc.restore", json!({"revision": revision, "mode": mode}))?;
    app.dialog = None;
    app.tool = None;
    app.params = None;
    app.menu.props = None;
    crate::dim_view::cancel();
    let save_count = app.session.document_history.revision;
    let revision = revision.to_string();
    let count = save_count.to_string();
    let message = if mode == "readonly" {
        i18n::format("ui.revisions.opened_readonly", &[("revision", &revision)])
    } else {
        i18n::format("ui.revisions.restored", &[("revision", &revision), ("count", &count)])
    };
    app.set_status(message, false);
    Ok(())
}

fn rows_of(history: &DocumentHistory, selected: Option<u64>) -> Vec<Row> {
    let count = history.entries.len();
    let mut rows = Vec::with_capacity(count);
    for (index, entry) in history.entries.iter().enumerate() {
        let chosen = selected == Some(entry.revision);
        rows.push(Row {
            revision: entry.revision,
            format_version: entry.format_version,
            action: entry.action.clone(),
            has_snapshot: entry.snapshot.is_some(),
            rank: count.saturating_sub(index).saturating_sub(1),
            feature_count: feature_count(entry.snapshot.as_ref()),
            features: if chosen { feature_names(entry.snapshot.as_ref()) } else { Vec::new() },
        });
    }
    rows
}

fn feature_count(snapshot: Option<&Value>) -> Option<usize> {
    snapshot.and_then(|value| value.get("features")).and_then(Value::as_array).map(Vec::len)
}

fn feature_names(snapshot: Option<&Value>) -> Vec<String> {
    let Some(features) = snapshot.and_then(|value| value.get("features")).and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    for feature in features.iter().take(12) {
        let Some(name) = feature.get("name").and_then(Value::as_str) else { continue };
        if !name.is_empty() {
            names.push(name.to_string());
        }
    }
    names
}

fn snapshot_state(action: &str, has_snapshot: bool) -> SnapshotState {
    if has_snapshot {
        SnapshotState::Restorable
    } else if action == "opened" {
        SnapshotState::OlderFile
    } else {
        SnapshotState::Dropped
    }
}

fn status_text(state: SnapshotState, rank: usize, max_versions: usize) -> String {
    let count = max_versions.to_string();
    match state {
        SnapshotState::Restorable => i18n::tr("ui.revisions.snapshot.restorable").to_string(),
        SnapshotState::OlderFile => i18n::tr("ui.revisions.snapshot.older").to_string(),
        SnapshotState::Dropped if rank >= max_versions => i18n::format("ui.revisions.snapshot.dropped", &[("count", &count)]),
        SnapshotState::Dropped => i18n::tr("ui.revisions.snapshot.none").to_string(),
    }
}

fn status_color(state: SnapshotState, tokens: Tokens) -> egui::Color32 {
    match state {
        SnapshotState::Restorable => tokens.accent,
        SnapshotState::Dropped | SnapshotState::OlderFile => tokens.text_dim,
    }
}

fn action_label(action: &str) -> String {
    match action {
        "saved" => i18n::tr("ui.revisions.action.saved").to_string(),
        "opened" => i18n::tr("ui.revisions.action.opened").to_string(),
        other => other.to_string(),
    }
}

fn feature_line(total: usize) -> String {
    if total == 0 {
        i18n::tr("ui.revisions.features.none").to_string()
    } else if total == 1 {
        i18n::tr("ui.revisions.features.one").to_string()
    } else {
        let count = total.to_string();
        i18n::format("ui.revisions.features.count", &[("count", &count)])
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use solidcraft_engine::doc::document_history::{DocumentHistory, MAX_SNAPSHOTS, SnapshotLimits};

    use super::open;
    use crate::scenario::Harness;

    fn save_snapshot(app: &mut crate::SolveApp) {
        let limits = SnapshotLimits { max_versions: app.session.revision_limits.max_versions, max_bytes: app.session.revision_limits.max_bytes };
        let snapshot = DocumentHistory::model_snapshot(&app.session.design(), limits.max_bytes);
        std::sync::Arc::make_mut(&mut app.session.document_history).record_save_with(snapshot, limits);
    }

    #[test]
    fn start_opens_the_window_and_execute_does_not() {
        let mut h = Harness::new();
        h.app.run("doc.revisions", json!({})).unwrap();
        assert!(h.app.revisions.is_none(), "execute lists revisions and does not open the window");
        h.step(&json!({"start": "doc.revisions"})).unwrap();
        assert!(h.app.revisions.is_some(), "ui.start opens the window");
        let listed = h.app.run("doc.revisions", json!({})).unwrap();
        assert_eq!(listed["revision"].as_u64(), Some(0));
        assert!(listed["entries"].as_array().is_some_and(|entries| entries.is_empty()));
        assert!(h.app.revisions.is_some(), "execute leaves the window open");
        h.frames(2);
        assert!(h.widget("No revisions yet. Save the design to record the first one.").is_some());
        assert!(h.widget("Current save count: 0").is_some());

        h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
        h.app.revisions = None;
        h.step(&json!({"call": "ui.home", "params": {"open": true}})).unwrap();
        h.step(&json!({"click": {"handle": "home:revisions"}})).unwrap();
        assert!(h.app.revisions.is_some(), "File view, Revisions opens the window");
        assert!(!h.app.home.open);
    }

    #[test]
    fn restore_rolls_the_working_model_back_and_read_only_opens_the_later_save() {
        let mut h = Harness::new();
        h.app.run("solid.box", json!({"length": 40, "width": 20, "height": 10, "name": "First"})).unwrap();
        let first = h.app.session.doc.features.first().map(|feature| feature.id);
        save_snapshot(&mut h.app);
        h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10, "corner": [100, 0, 0], "name": "Second"})).unwrap();
        save_snapshot(&mut h.app);
        assert_eq!(h.app.session.doc.features.len(), 2);
        assert_eq!(h.app.session.document_history.revision, 2);

        open(&mut h.app);
        h.frames(2);
        assert!(h.widget("Current save count: 2").is_some());
        assert!(h.widget("Restorable snapshots: 2 of the newest 2.").is_some());
        assert!(h.widget("Restorable snapshot").is_some());

        h.step(&json!({"widget": "Revision 1"})).unwrap();
        h.frames(2);
        assert!(h.widget("1 feature in this snapshot.").is_some(), "selecting a revision shows the features stored in it");
        assert!(h.widget("First").is_some());
        h.step(&json!({"widget": "Restore"})).unwrap();
        h.frames(1);
        assert_eq!(h.app.session.doc.features.len(), 1);
        assert_eq!(h.app.session.doc.features.first().map(|feature| feature.id), first);
        assert_eq!(h.app.session.document_history.revision, 2, "restore keeps the save count");
        assert!(h.app.session.revision_view.is_none());
        assert!(h.app.revisions.is_some());
        let volume = h.app.run("inspect.measure", json!({})).unwrap();
        assert!((volume["total"]["volume_mm3"].as_f64().unwrap() - 8000.0).abs() < 1e-6, "{volume}");

        h.step(&json!({"widget": "Revision 2"})).unwrap();
        h.frames(2);
        assert!(h.widget("2 features in this snapshot.").is_some());
        h.step(&json!({"widget": "Open read-only"})).unwrap();
        h.frames(2);
        assert_eq!(h.app.session.doc.features.len(), 2);
        assert_eq!(h.app.session.revision_view, Some(2));
        assert!(h.widget("Revision 2 is open read-only. Edits and Save stay off until you restore a working model or use Save As.").is_some());
        assert!(h.app.run("solid.box", json!({"length": 1, "width": 1, "height": 1})).is_err());
        let later = h.app.run("inspect.measure", json!({})).unwrap();
        assert!((later["total"]["volume_mm3"].as_f64().unwrap() - 9000.0).abs() < 1e-6, "{later}");
    }

    #[test]
    fn dropped_snapshot_and_older_file_say_so() {
        let mut h = Harness::new();
        h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
        for _ in 0..MAX_SNAPSHOTS + 1 {
            save_snapshot(&mut h.app);
        }
        assert!(h.app.session.document_history.entries.first().is_some_and(|entry| entry.snapshot.is_none()));
        assert_eq!(h.app.session.document_history.entries.iter().filter(|entry| entry.snapshot.is_some()).count(), MAX_SNAPSHOTS);
        open(&mut h.app);
        h.frames(2);
        let dropped = format!("Snapshot dropped. This revision is older than the newest {MAX_SNAPSHOTS} that can keep one.");
        assert!(h.widget(&dropped).is_some(), "a pruned revision says the snapshot was dropped");
        assert!(h.widget(&format!("Restorable snapshots: {MAX_SNAPSHOTS} of the newest {MAX_SNAPSHOTS}.")).is_some());
        let features = h.app.session.doc.features.len();
        let revision = h.app.session.document_history.revision;
        h.step(&json!({"widget": "Revision 1"})).unwrap();
        h.frames(1);
        h.step(&json!({"widget": "Restore"})).unwrap();
        assert_eq!(h.app.session.doc.features.len(), features, "a dropped snapshot cannot be restored");
        assert_eq!(h.app.session.document_history.revision, revision);

        let mut older = Harness::new();
        older.app.session.document_history = std::sync::Arc::new(DocumentHistory::migrated(1));
        open(&mut older.app);
        older.frames(2);
        assert!(older.widget("No snapshot. This revision records an older file that did not store one.").is_some());
        assert!(older.widget("Current save count: 0").is_some());
        assert!(older.widget("Format solidcraft/1").is_some());
        older.step(&json!({"widget": "Revision 0"})).unwrap();
        older.frames(1);
        older.step(&json!({"widget": "Restore"})).unwrap();
        assert!(older.app.session.doc.features.is_empty());
        assert_eq!(older.app.session.document_history.revision, 0);
    }

    #[test]
    fn a_worker_save_adopts_the_revision_onto_the_open_session() {
        let mut h = Harness::new();
        h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
        h.app.preferences.revision_history = true;
        h.app.session.revision_limits.enabled = true;
        let path = h.dir.join("Plate.sc");
        assert!(crate::save_job::start(&mut h.app, "file.save_as", json!({"path": path.to_string_lossy()})));
        h.frame();
        h.settle();
        assert!(h.app.saving.is_none());
        assert_eq!(h.app.session.document_history.revision, 1);
        assert!(h.app.session.document_history.entries.first().is_some_and(|entry| entry.snapshot.is_some()));
        assert!(!h.app.session.is_dirty());
    }
}
