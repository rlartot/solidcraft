use serde_json::{Value, json};

use super::{RevisionOverlayParams, RevisionOverlayResult, RevisionPictureParams, RevisionPictureResult};
use crate::Session;
use crate::schema::tests::{assert_keys, conforms};
use crate::schema::{ParamCheck, input_schema_for, output_schema_for};

#[test]
fn schemas_and_the_key_check_agree() {
    assert_keys(input_schema_for::<RevisionPictureParams>(), &["path", "revision"]);
    assert_keys(input_schema_for::<RevisionOverlayParams>(), &["from", "path", "to"]);
}

fn run(s: &mut Session, id: &str, p: Value) -> Value {
    s.execute(id, &p).unwrap_or_else(|e| panic!("{id} {p}: {e}"))
}

fn matches(schema: schemars::Schema, id: &str, reply: &Value) {
    let root = schema.as_value();
    assert!(conforms(root, root, reply), "{id} reply does not match its schema: {reply}");
}

#[test]
fn replies_match_their_schemas() {
    let d = std::env::temp_dir().join(format!("solidcraft-revision-visual-schema-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap_or_else(|e| panic!("{e}"));
    let at = |n: &str| d.join(n).to_string_lossy().into_owned();
    let mut s = Session { param_check: ParamCheck::Warn, ..Session::default() };
    s.revision_limits.enabled = true;
    run(&mut s, "solid.box", json!({"length": 10, "width": 10, "height": 10}));
    run(&mut s, "file.save_as", json!({"path": at("design.sc")}));
    run(&mut s, "solid.box", json!({"length": 4, "width": 4, "height": 14, "corner": [3, 3, 0], "operation": "join"}));
    run(&mut s, "file.save", json!({}));
    let picture = run(&mut s, "doc.revision.picture", json!({"revision": 1, "path": at("r1.png")}));
    assert_eq!(picture["revision"].as_u64(), Some(1), "{picture}");
    matches(output_schema_for::<RevisionPictureResult>(), "doc.revision.picture", &picture);
    let current = run(&mut s, "doc.revision.picture", json!({"revision": "current", "path": at("now.png")}));
    assert_eq!(current["revision"].as_str(), Some("current"), "{current}");
    matches(output_schema_for::<RevisionPictureResult>(), "doc.revision.picture", &current);
    let overlay = run(&mut s, "doc.revision.overlay", json!({"from": 1, "path": at("diff.png")}));
    assert_eq!(overlay["to"].as_str(), Some("current"), "{overlay}");
    matches(output_schema_for::<RevisionOverlayResult>(), "doc.revision.overlay", &overlay);
    let plain = run(&mut s, "doc.revision.overlay", json!({"from": 1, "to": 2}));
    assert!(plain.get("path").is_none(), "{plain}");
    matches(output_schema_for::<RevisionOverlayResult>(), "doc.revision.overlay", &plain);
    let warned = run(&mut s, "doc.revision.overlay", json!({"from": 1, "colour": "red"}));
    assert!(warned["param_warnings"].as_array().is_some_and(|w| !w.is_empty()), "{warned}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn bad_calls_are_refused_by_the_contract() {
    let mut s = Session { param_check: ParamCheck::Strict, ..Session::default() };
    for (id, p) in [
        ("doc.revision.picture", json!({"revision": "latest", "path": "/tmp/x.png"})),
        ("doc.revision.picture", json!({"revision": 1})),
        ("doc.revision.overlay", json!({"from": -1})),
        ("doc.revision.overlay", json!({"from": 1, "extra": true})),
    ] {
        assert!(s.execute(id, &p).is_err(), "{id} {p}");
    }
}
