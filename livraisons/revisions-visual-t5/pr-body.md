Changes a default: no

## What

Pictures and comparisons of saved revisions, as a follow-up to the Revisions window (#16388, parked). Not for opening until #16388 moves.

- `doc.revision.picture` and `doc.revision.overlay` commands; a revision's stored model is evaluated in a scratch session, never in the open one.
- Revisions window: a thumbnail per revision and a "Compare with current" overlay (grey in both, green added, red removed), with the differences laid see-through in the 3D view.
- Typed schemas for both commands; kernel-cases exemption; the pictures and the comparison are computed beside the window thread (a copy of the session), cached in memory only.

## Not done

- No cache in the design file (a design question for the maintainer).
- Rebase onto #16388: parked.
- Tests: written, **not run** in the cloud (the engine test crate is killed by the out-of-memory killer at ~13.8 GB). Only `cargo check --tests` passed for `solidcraft-engine` and `solidcraft-ui-egui`. fmt checked on the touched files; clippy not run.
