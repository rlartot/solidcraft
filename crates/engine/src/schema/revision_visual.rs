//! Contracts and result types for the commands in `cmd/revision_visual.rs`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The word that names the working model in place of a revision number.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum CurrentModel {
    /// The model open now, saved or not.
    Current,
}

/// Which model to draw: a revision's save count, or the working model.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum RevisionRef {
    /// The save count of a revision that kept a snapshot, from `doc.revisions`.
    Revision(u64),
    /// The working model.
    Current(CurrentModel),
}

/// Draw one saved revision to a PNG file. The revision's stored model is evaluated on its own, so
/// the open design and its undo history are not changed. A revision with no snapshot is refused.
#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct RevisionPictureParams {
    /// The revision to draw: its save count from `doc.revisions`, or `"current"`.
    pub revision: RevisionRef,
    /// The `.png` file to write.
    pub path: String,
}

/// What `doc.revision.picture` returns.
#[derive(Debug, Serialize, JsonSchema)]
pub struct RevisionPictureResult {
    /// The revision drawn: its save count, or `"current"`.
    pub revision: RevisionRef,
    /// The file written.
    pub path: String,
    /// The picture's width, in pixels.
    pub width: usize,
    /// The picture's height, in pixels.
    pub height: usize,
    /// How many bodies the drawn model has.
    pub bodies: usize,
    /// In the warn parameter-check mode: what the call's parameters got wrong.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub param_warnings: Vec<String>,
}

/// Lay one revision over another and report what changed between them. Material both have is
/// grey, material only `to` has is green, and material only `from` had is red and see-through.
/// Bodies are matched by name and the volumes come from exact boolean cuts.
#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct RevisionOverlayParams {
    /// The earlier model: a revision's save count from `doc.revisions`.
    pub from: RevisionRef,
    /// The later model: a revision's save count, or `"current"`. Default: `"current"`. Must differ
    /// from `from`.
    #[serde(default)]
    pub to: Option<RevisionRef>,
    /// A `.png` file to write the overlay picture to. Default: no picture.
    #[serde(default)]
    pub path: Option<String>,
}

/// How one body differs between the two models.
#[derive(Clone, Copy, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum BodyStatus {
    /// The same material in both.
    Same,
    /// Material was added, removed or both.
    Changed,
    /// Only `to` has the body.
    Added,
    /// Only `from` had the body.
    Removed,
}

/// One body's place in the comparison.
#[derive(Debug, Serialize, JsonSchema)]
pub struct RevisionBodyChange {
    /// The body's name.
    pub name: String,
    /// How it differs.
    pub status: BodyStatus,
    /// The volume only `to` has, in mm³.
    pub added_mm3: f64,
    /// The volume only `from` had, in mm³.
    pub removed_mm3: f64,
    /// The body's volume in `from`, in mm³; null when `from` has no such body or it could not be
    /// measured.
    pub volume_from_mm3: Option<f64>,
    /// The body's volume in `to`, in mm³; null when `to` has no such body or it could not be
    /// measured.
    pub volume_to_mm3: Option<f64>,
}

/// What `doc.revision.overlay` returns.
#[derive(Debug, Serialize, JsonSchema)]
pub struct RevisionOverlayResult {
    /// The earlier model: a save count or `"current"`.
    pub from: RevisionRef,
    /// The later model: a save count or `"current"`.
    pub to: RevisionRef,
    /// The total volume only `to` has, in mm³.
    pub added_mm3: f64,
    /// The total volume only `from` had, in mm³.
    pub removed_mm3: f64,
    /// Every body of either model.
    pub bodies: Vec<RevisionBodyChange>,
    /// What could not be compared (a body too complex to cut, a limit reached).
    pub warnings: Vec<String>,
    /// The file written, when `path` was given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// In the warn parameter-check mode: what the call's parameters got wrong.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub param_warnings: Vec<String>,
}

#[cfg(test)]
#[path = "revision_visual_tests.rs"]
mod tests;
