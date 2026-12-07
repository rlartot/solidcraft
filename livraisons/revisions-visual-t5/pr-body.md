Changes a default: no

## What

Pictures and comparisons of saved revisions, as a follow-up to the Revisions window (#16388, parked). Not for opening until #16388 moves.

- `doc.revision.picture` and `doc.revision.overlay` commands; a revision's stored model is evaluated in a scratch session, never in the open one.
- Revisions window: a thumbnail per revision and a "Compare with current" overlay (grey in both, green added, red removed), with the differences laid see-through in the 3D view.
- Typed schemas for both commands; kernel-cases exemption; the pictures and the comparison are computed beside the window thread (a copy of the session), cached in memory only.

## Notes for review

- The scratch folder of the tests has one name per call, so the tests that share a process no longer remove each other's files.
- The window thread only builds textures and viewport pieces; pictures and the comparison are made on a thread over `Session::ahead()` (new accessor `Ahead::session`). The web build has no threads and computes at once.
- UI strings are in `assets/locales/pending/revision-visual.json` (en, fr).

## Screenshots to take with a built app (not made yet)

1. Revisions window with three saved revisions: thumbnails filled in.
2. Same window right after opening: thumbnails still loading (placeholders), to show the window opens at once.
3. "Compare with current" on revision 1: the overlay picture, the volumes and the changed bodies.
4. The 3D view with the see-through green/red pieces over the model.
5. The "Comparing…" state while a large design computes (optional).
Use the demo design from the `revision_demo` test (`SOLIDCRAFT_REVISION_DEMO=<folder> cargo test -p solidcraft-engine revision_demo -- --ignored`), no private files, no machine paths in the frame.

## Not done

- No cache in the design file (a design question for the maintainer).
- Rebase onto #16388: parked.
- Verification: to be filled in from the run on the maintainer's machine (fmt, clippy `-D warnings`, `cargo test … revision schema::revision_visual`, `cargo xtask kernel-cases --coverage`); the cloud build could not run the tests (out of memory).
