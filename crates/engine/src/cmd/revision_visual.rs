//! Revisions seen, not only listed: a picture of any saved revision, and two revisions laid
//! over each other in one picture.
//!
//! PROTOTYPE (fork only, not proposed upstream yet). It builds on the in-file save history of
//! `doc.revisions` / `doc.restore`: a revision with a stored snapshot is evaluated in a scratch
//! session, never in the open one, so nothing here changes the design or its undo history.
//!
//! - `doc.revision.picture` draws a revision the way a save draws the design's own picture.
//! - `doc.revision.overlay` lays revision `from` over revision `to` (default: the working
//!   model). Each body is matched by name. Material both have is grey, material only `to` has
//!   (added) is green, material only `from` had (removed) is red and see-through. The volumes
//!   come from exact cuts, as `inspect.compare` measures them.

use std::sync::Arc;

use serde_json::Value;
use solidcraft_doc::Document;
use solidcraft_doc::document_history::DocumentHistory;
use solidcraft_geom::Mesh;
use solidcraft_kernel::{Body, BoolOp, MeshTolerance};
use solidcraft_viewport::{Rgb, Scene, SceneLine, SceneMesh};

use super::CommandSpec;
use crate::params::bad;
use crate::schema::revision_visual::{
    BodyStatus, CurrentModel, RevisionBodyChange, RevisionOverlayParams, RevisionOverlayResult, RevisionPictureParams, RevisionPictureResult,
    RevisionRef,
};
use crate::schema::{TypedContract, output_schema_for};
use crate::{EngineError, Result, Session};

const PICTURE: &str = "doc.revision.picture";
const OVERLAY: &str = "doc.revision.overlay";

/// Bodies compared at most: each one costs three booleans.
const MAX_BODIES: usize = 64;
/// Triangles drawn at most, over every piece.
const MAX_TRIANGLES: usize = 1_000_000;
/// Display chord of the pieces, mm.
const CHORD: f64 = 0.05;

pub const ADDED: Rgb = Rgb(0x2f, 0x9e, 0x44);
pub const REMOVED: Rgb = Rgb(0xe0, 0x31, 0x31);
/// See-through, so the kept material inside a removed region still shows.
const REMOVED_OPACITY: f32 = 0.38;

const PICTURE_CONTRACT: TypedContract<RevisionPictureParams> = TypedContract::new();
const OVERLAY_CONTRACT: TypedContract<RevisionOverlayParams> = TypedContract::new();

pub static COMMANDS: &[CommandSpec] = &[
    CommandSpec::new(PICTURE, "Revision Picture", crate::checked!("doc.revision.picture", picture))
        .noundo()
        .doc_only()
        .icon("restore")
        .contract(&PICTURE_CONTRACT)
        .output(output_schema_for::<RevisionPictureResult>)
        .params(
            "revision: a revision from doc.revisions, or \"current\"; path: a .png file to write → revision, path, width, height, bodies. \
         The revision's stored model is evaluated on its own; the open design is not changed",
        ),
    CommandSpec::new(OVERLAY, "Compare Revisions", crate::checked!("doc.revision.overlay", overlay))
        .noundo()
        .doc_only()
        .icon("compare")
        .contract(&OVERLAY_CONTRACT)
        .output(output_schema_for::<RevisionOverlayResult>)
        .params(
            "from: a revision from doc.revisions; to?: another revision or \"current\" (default \"current\"); path?: a .png file to write the \
         overlay to (grey: in both, green: added in `to`, red see-through: removed since `from`) → from, to, added_mm3, removed_mm3, \
         bodies: [{name, status: same|changed|added|removed, added_mm3, removed_mm3, volume_from_mm3, volume_to_mm3}], warnings, path",
        ),
];

/// Which model a parameter names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    Current,
    Revision(u64),
}

impl Which {
    fn label(self) -> RevisionRef {
        match self {
            Which::Current => RevisionRef::Current(CurrentModel::Current),
            Which::Revision(r) => RevisionRef::Revision(r),
        }
    }
}

fn which(cmd: &str, p: &Value, key: &str, default: Option<Which>) -> Result<Which> {
    match p.get(key) {
        None | Some(Value::Null) => default.ok_or_else(|| bad(cmd, format!("`{key}` is required: a revision number or \"current\""))),
        Some(Value::String(s)) if s == "current" => Ok(Which::Current),
        Some(v) => v.as_u64().map(Which::Revision).ok_or_else(|| bad(cmd, format!("`{key}` must be a revision number or \"current\""))),
    }
}

fn png_path(cmd: &str, p: &Value, required: bool) -> Result<Option<String>> {
    match p.get("path") {
        None | Some(Value::Null) if !required => Ok(None),
        Some(Value::String(path)) if path.len() <= 4096 && std::path::Path::new(path).extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) => {
            solidcraft_io::vfs::check(path).map_err(|e| EngineError::Other(e.to_string()))?;
            Ok(Some(path.clone()))
        }
        _ => Err(bad(cmd, "`path` is a .png file to write the picture to")),
    }
}

fn write_png(path: &str, png: &[u8]) -> Result<()> {
    solidcraft_io::vfs::check(path).map_err(|e| EngineError::Other(e.to_string()))?;
    solidcraft_io::write_atomic(std::path::Path::new(path), png, false).map_err(|e| EngineError::Other(format!("{path}: {e}")))
}

/// The document a revision's snapshot holds, ready for a scratch session.
fn snapshot_doc(s: &Session, cmd: &str, revision: u64) -> Result<Document> {
    let snapshot = s
        .document_history
        .entries
        .iter()
        .rev()
        .find(|entry| entry.revision == revision)
        .and_then(|entry| entry.snapshot.as_ref())
        .ok_or_else(|| bad(cmd, format!("revision {revision} has no stored model; it was pruned or recorded before snapshots")))?;
    let text = serde_json::to_string(snapshot).map_err(|e| EngineError::Other(format!("revision {revision}: {e}")))?;
    let mut doc = Document::from_json(&text)?;
    super::component_link::resolve_design_links(&mut doc, s.path.as_deref());
    doc.document_history = DocumentHistory::default();
    Ok(doc)
}

/// A scratch session on a revision: evaluated on its own, never the open design.
pub fn revision_session(s: &Session, cmd: &str, revision: u64) -> Result<Session> {
    Ok(Session::new(snapshot_doc(s, cmd, revision)?))
}

/// The picture of one revision (`Which::Current`: the open design's), as a save draws it.
pub fn revision_picture(s: &Session, which: Which) -> Result<crate::thumbnail::Picture> {
    let picture = match which {
        Which::Current => crate::thumbnail::render(s),
        Which::Revision(r) => crate::thumbnail::render(&revision_session(s, PICTURE, r)?),
    };
    picture.ok_or_else(|| bad(PICTURE, "this revision has nothing to draw (no shown body or sketch), or is too large to draw"))
}

/// [`revision_picture`] as PNG bytes.
pub fn revision_png(s: &Session, which: Which) -> Result<Vec<u8>> {
    crate::thumbnail::encode(&revision_picture(s, which)?).ok_or_else(|| bad(PICTURE, "the picture could not be encoded"))
}

fn picture(s: &mut Session, p: &Value) -> Result<Value> {
    let which = which(PICTURE, p, "revision", None)?;
    let path = png_path(PICTURE, p, true)?.ok_or_else(|| bad(PICTURE, "`path` is required"))?;
    let png = revision_png(s, which)?;
    write_png(&path, &png)?;
    let bodies = match which {
        Which::Current => s.world_state()?.bodies.len(),
        Which::Revision(r) => revision_session(s, PICTURE, r)?.world_state()?.bodies.len(),
    };
    let [width, height] = crate::thumbnail::SIZE;
    let reply = RevisionPictureResult { revision: which.label(), path, width, height, bodies, param_warnings: Vec::new() };
    serde_json::to_value(reply).map_err(|e| bad(PICTURE, e.to_string()))
}

/// One body's place in the comparison.
#[derive(Clone, Debug)]
pub struct BodyChange {
    pub name: String,
    /// same | changed | added | removed
    pub status: &'static str,
    pub added_mm3: f64,
    pub removed_mm3: f64,
    pub volume_from_mm3: Option<f64>,
    pub volume_to_mm3: Option<f64>,
}

/// Two revisions laid over each other: the scene and what changed.
pub struct Overlay {
    pub scene: Scene,
    /// The added (green) and removed (red) pieces alone, to lay over the model in the viewport.
    pub ghost: Vec<(Arc<Mesh>, Rgb)>,
    pub bodies: Vec<BodyChange>,
    pub warnings: Vec<String>,
}

fn volume(b: &Body) -> Option<f64> {
    solidcraft_kernel::measure_mass(b).ok().map(|m| m.volume).filter(|v| v.is_finite())
}

fn pieces_volume(b: &Option<Body>) -> f64 {
    b.as_ref().and_then(volume).map_or(0.0, f64::abs)
}

/// Pushes `body` drawn in `color` and its sharp edges into `scene`.
fn draw(scene: &mut Scene, triangles: &mut usize, body: &Body, color: Rgb, opacity: f32, edge: Rgb) -> std::result::Result<(), String> {
    let mesh: Mesh = body.mesh(&MeshTolerance::display(CHORD)).map_err(|e| e.to_string())?;
    *triangles = triangles.saturating_add(mesh.triangles.len());
    if *triangles > MAX_TRIANGLES {
        return Err("too many triangles to draw".to_string());
    }
    for (i, points) in mesh.edges.iter().enumerate() {
        if mesh.shaded_edge_visible(i) {
            scene.lines.push(SceneLine {
                points: points.clone(),
                color: edge,
                alpha: if opacity < 1.0 { 0.7 } else { 1.0 },
                width: 2.0,
                on_top: false,
            });
        }
    }
    let mut m = SceneMesh::solid(Arc::new(mesh), color);
    m.opacity = opacity;
    scene.meshes.push(m);
    Ok(())
}

/// Lay `from` over `to`, body by body.
pub fn overlay_sessions(from: &Session, to: &Session) -> Result<Overlay> {
    let (a, b) = (from.world_state()?, to.world_state()?);
    if a.bodies.len() > MAX_BODIES || b.bodies.len() > MAX_BODIES {
        return Err(bad(OVERLAY, format!("more than {MAX_BODIES} bodies: not compared")));
    }
    let mut scene = Scene::default();
    let mut triangles = 0usize;
    let mut bodies = Vec::new();
    let mut warnings = Vec::new();
    let mut names: Vec<String> = b.bodies.iter().map(|x| x.name.clone()).collect();
    for x in &a.bodies {
        if !names.contains(&x.name) {
            names.push(x.name.clone());
        }
    }
    let edge = crate::view::colors::EDGE;
    for name in names {
        let (old, new) = (a.body(&name), b.body(&name));
        let mut note = |e: String| warnings.push(format!("`{name}`: {e}"));
        match (old, new) {
            (None, Some(n)) => {
                let v = volume(&n.body);
                if let Err(e) = draw(&mut scene, &mut triangles, &n.body, ADDED, 1.0, edge) {
                    note(e);
                }
                bodies.push(BodyChange {
                    name,
                    status: "added",
                    added_mm3: v.unwrap_or(0.0),
                    removed_mm3: 0.0,
                    volume_from_mm3: None,
                    volume_to_mm3: v,
                });
            }
            (Some(o), None) => {
                let v = volume(&o.body);
                if let Err(e) = draw(&mut scene, &mut triangles, &o.body, REMOVED, REMOVED_OPACITY, REMOVED) {
                    note(e);
                }
                bodies.push(BodyChange {
                    name,
                    status: "removed",
                    added_mm3: 0.0,
                    removed_mm3: v.unwrap_or(0.0),
                    volume_from_mm3: v,
                    volume_to_mm3: None,
                });
            }
            (Some(o), Some(n)) => {
                let (vo, vn) = (volume(&o.body), volume(&n.body));
                if !(o.is_closed() && n.is_closed()) {
                    // Sheets have no inside to cut: draw the newer one as it is.
                    if let Err(e) = draw(&mut scene, &mut triangles, &n.body, crate::view::colors::BODY, 1.0, edge) {
                        note(e);
                    }
                    bodies.push(BodyChange { name, status: "same", added_mm3: 0.0, removed_mm3: 0.0, volume_from_mm3: vo, volume_to_mm3: vn });
                    continue;
                }
                let op = |x: &Body, y: &Body, op: BoolOp| solidcraft_kernel::boolean(x, y, op).map_err(|e| e.to_string());
                let jobs = [0usize, 1, 2];
                let mut done = solidcraft_kernel::map_on_threads(&jobs, 3, |k| match k {
                    0 => op(&n.body, &o.body, BoolOp::Intersect),
                    1 => op(&n.body, &o.body, BoolOp::Cut),
                    _ => op(&o.body, &n.body, BoolOp::Cut),
                })
                .into_iter()
                .map(|r| r.unwrap_or_else(|| Err("the boolean failed".to_string())));
                let mut next = || done.next().unwrap_or_else(|| Err("the boolean failed".to_string()));
                let (common, added, removed) = (next(), next(), next());
                let (common, added, removed) = match (common, added, removed) {
                    (Ok(c), Ok(ad), Ok(re)) => (c, ad, re),
                    (c, ad, re) => {
                        let why = [c.err(), ad.err(), re.err()].into_iter().flatten().next().unwrap_or_default();
                        note(format!("the cuts could not be made ({why}); drawn as the newer body"));
                        if let Err(e) = draw(&mut scene, &mut triangles, &n.body, crate::view::colors::BODY, 1.0, edge) {
                            note(e);
                        }
                        bodies.push(BodyChange { name, status: "changed", added_mm3: 0.0, removed_mm3: 0.0, volume_from_mm3: vo, volume_to_mm3: vn });
                        continue;
                    }
                };
                let (va, vr) = (pieces_volume(&added), pieces_volume(&removed));
                // Below a thousandth of a cubic millimetre per side, nothing changed.
                let changed = va > 1e-3 || vr > 1e-3;
                let mut err = None;
                if changed {
                    for (piece, color, opacity, line) in
                        [(&common, crate::view::colors::BODY, 1.0, edge), (&added, ADDED, 1.0, edge), (&removed, REMOVED, REMOVED_OPACITY, REMOVED)]
                    {
                        if let Some(piece) = piece
                            && let Err(e) = draw(&mut scene, &mut triangles, piece, color, opacity, line)
                        {
                            err = Some(e);
                        }
                    }
                } else if let Err(e) = draw(&mut scene, &mut triangles, &n.body, crate::view::colors::BODY, 1.0, edge) {
                    err = Some(e);
                }
                if let Some(e) = err {
                    note(e);
                }
                bodies.push(BodyChange {
                    name,
                    status: if changed { "changed" } else { "same" },
                    added_mm3: if changed { va } else { 0.0 },
                    removed_mm3: if changed { vr } else { 0.0 },
                    volume_from_mm3: vo,
                    volume_to_mm3: vn,
                });
            }
            (None, None) => {}
        }
    }
    let ghost = scene.meshes.iter().filter(|m| m.color == ADDED || m.color == REMOVED).map(|m| (m.mesh.clone(), m.color)).collect();
    Ok(Overlay { scene, ghost, bodies, warnings })
}

/// The overlay of `from` over `to` in this session's history, and its picture.
pub fn overlay_of(s: &Session, from: Which, to: Which) -> Result<(Overlay, Option<crate::thumbnail::Picture>)> {
    let scratch = |w: Which| -> Result<Option<Session>> {
        match w {
            Which::Current => Ok(None),
            Which::Revision(r) => revision_session(s, OVERLAY, r).map(Some),
        }
    };
    let (fa, fb) = (scratch(from)?, scratch(to)?);
    let mut overlay = overlay_sessions(fa.as_ref().unwrap_or(s), fb.as_ref().unwrap_or(s))?;
    let picture = crate::thumbnail::render_scene(std::mem::take(&mut overlay.scene));
    Ok((overlay, picture))
}

fn round3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

fn overlay(s: &mut Session, p: &Value) -> Result<Value> {
    let from = which(OVERLAY, p, "from", None)?;
    let to = which(OVERLAY, p, "to", Some(Which::Current))?;
    if from == to {
        return Err(bad(OVERLAY, "`from` and `to` must be two different revisions"));
    }
    let path = png_path(OVERLAY, p, false)?;
    let (overlay, picture) = overlay_of(s, from, to)?;
    let written = match path {
        Some(path) => {
            let png = picture
                .and_then(|p| crate::thumbnail::encode(&p))
                .ok_or_else(|| bad(OVERLAY, "the overlay has nothing to draw, or is too large to draw"))?;
            write_png(&path, &png)?;
            Some(path)
        }
        None => None,
    };
    let status = |s: &str| match s {
        "added" => BodyStatus::Added,
        "removed" => BodyStatus::Removed,
        "changed" => BodyStatus::Changed,
        _ => BodyStatus::Same,
    };
    let reply = RevisionOverlayResult {
        from: from.label(),
        to: to.label(),
        added_mm3: round3(overlay.bodies.iter().map(|b| b.added_mm3).sum()),
        removed_mm3: round3(overlay.bodies.iter().map(|b| b.removed_mm3).sum()),
        bodies: overlay
            .bodies
            .iter()
            .map(|b| RevisionBodyChange {
                name: b.name.clone(),
                status: status(b.status),
                added_mm3: round3(b.added_mm3),
                removed_mm3: round3(b.removed_mm3),
                volume_from_mm3: b.volume_from_mm3.map(round3),
                volume_to_mm3: b.volume_to_mm3.map(round3),
            })
            .collect(),
        warnings: overlay.warnings,
        path: written,
        param_warnings: Vec::new(),
    };
    serde_json::to_value(reply).map_err(|e| bad(OVERLAY, e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use solidcraft_doc::document_history::{RevisionHistoryOptions, SnapshotLimits};

    fn saved_twice() -> (Session, std::path::PathBuf) {
        // One folder a call: the tests run side by side in one process, and each removes its own.
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("sc-revision-visual-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("part.sc");
        let mut s = Session { revision_limits: RevisionHistoryOptions { enabled: true, ..RevisionHistoryOptions::default() }, ..Session::default() };
        let _ = SnapshotLimits::standard();
        s.execute("solid.box", &json!({"length": 40, "width": 20, "height": 10})).unwrap();
        s.execute("file.save", &json!({"path": path.to_str().unwrap()})).unwrap();
        s.execute("solid.box", &json!({"length": 10, "width": 10, "height": 30})).unwrap();
        s.execute("file.save", &json!({})).unwrap();
        (s, dir)
    }

    #[test]
    fn a_revision_has_a_picture_and_two_revisions_an_overlay() {
        let (mut s, dir) = saved_twice();
        let revs: Vec<u64> = s.document_history.entries.iter().filter(|e| e.snapshot.is_some()).map(|e| e.revision).collect();
        assert_eq!(revs.len(), 2, "{revs:?}");
        let png = dir.join("r1.png");
        let out = s.execute(PICTURE, &json!({"revision": revs[0], "path": png.to_str().unwrap()})).unwrap();
        assert_eq!(out["bodies"], 1);
        assert!(std::fs::metadata(&png).unwrap().len() > 100);
        let over = dir.join("overlay.png");
        let out = s.execute(OVERLAY, &json!({"from": revs[0], "path": over.to_str().unwrap()})).unwrap();
        assert!(std::fs::metadata(&over).unwrap().len() > 100);
        // The second box is a new body: 10 × 10 × 30 added, nothing removed.
        let added = out["added_mm3"].as_f64().unwrap();
        assert!((added - 3000.0).abs() < 1.0, "{out}");
        assert_eq!(out["removed_mm3"].as_f64().unwrap(), 0.0, "{out}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn hostile_revisions_are_refused() {
        let (mut s, dir) = saved_twice();
        for p in
            [json!({}), json!({"from": -1}), json!({"from": "x"}), json!({"from": 99}), json!({"from": "current"}), json!({"from": 1, "path": 3})]
        {
            assert!(s.execute(OVERLAY, &p).is_err(), "{p}");
        }
        for p in [json!({"revision": 1}), json!({"revision": 999, "path": "/tmp/x.png"}), json!({"revision": 1, "path": "a.txt"})] {
            assert!(s.execute(PICTURE, &p).is_err(), "{p}");
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Writes the pictures of a three-save design to `SOLIDCRAFT_REVISION_DEMO` (a folder), to
    /// look at: `cargo test -p solidcraft-engine revision_demo -- --ignored`.
    #[test]
    #[ignore = "demo: writes pictures"]
    fn revision_demo() {
        let Ok(out) = std::env::var("SOLIDCRAFT_REVISION_DEMO") else { return };
        let out = std::path::PathBuf::from(out);
        std::fs::create_dir_all(&out).unwrap();
        let path = out.join("support.sc");
        let mut s = Session { revision_limits: RevisionHistoryOptions { enabled: true, ..RevisionHistoryOptions::default() }, ..Session::default() };
        let run = |s: &mut Session, id: &str, p: Value| s.execute(id, &p).unwrap_or_else(|e| panic!("{id}: {e}"));
        run(&mut s, "solid.box", json!({"length": 80, "width": 40, "height": 10, "name": "Plate", "body_name": "Support"}));
        run(&mut s, "file.save", json!({"path": path.to_str().unwrap()}));
        run(
            &mut s,
            "solid.cylinder",
            json!({"radius": 9, "height": 22, "base": [20, 20, 10], "operation": "join", "targets": ["Support"], "name": "Boss"}),
        );
        run(
            &mut s,
            "solid.box",
            json!({"length": 30, "width": 12, "height": 6, "corner": [45, 14, 4], "operation": "cut", "targets": ["Support"], "name": "Slot"}),
        );
        run(&mut s, "file.save", json!({}));
        run(
            &mut s,
            "solid.box",
            json!({"length": 14, "width": 40, "height": 10, "corner": [66, 0, 0], "operation": "cut", "targets": ["Support"], "name": "Trim"}),
        );
        run(
            &mut s,
            "solid.cylinder",
            json!({"radius": 4.5, "height": 40, "base": [20, 20, -5], "operation": "cut", "targets": ["Support"], "name": "Bore"}),
        );
        run(
            &mut s,
            "solid.box",
            json!({"length": 10, "width": 40, "height": 30, "corner": [-10, 0, 0], "operation": "join", "targets": ["Support"], "name": "Wall"}),
        );
        run(&mut s, "file.save", json!({}));
        let revs: Vec<u64> = s.document_history.entries.iter().filter(|e| e.snapshot.is_some()).map(|e| e.revision).collect();
        for r in &revs {
            let p = out.join(format!("revision-{r}.png"));
            run(&mut s, PICTURE, json!({"revision": r, "path": p.to_str().unwrap()}));
        }
        for (from, to) in [(revs[0], json!(revs[1])), (revs[1], json!(revs[2])), (revs[0], json!("current"))] {
            let p = out.join(format!("overlay-{from}-{}.png", to.to_string().trim_matches('"')));
            let reply = run(&mut s, OVERLAY, json!({"from": from, "to": to, "path": p.to_str().unwrap()}));
            std::fs::write(p.with_extension("json"), serde_json::to_string_pretty(&reply).unwrap()).unwrap();
        }
    }
}
