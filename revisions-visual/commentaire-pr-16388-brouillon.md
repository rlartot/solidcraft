<!-- Brouillon : NON publié. Images à glisser-déposer dans l'éditeur GitHub à la place des marqueurs [IMAGE …]. -->

Thanks for this, @SamD98. I tried the branch locally and built a small follow-up on top of it to see whether the Revisions window could also show *what* changed between saves. I'm not proposing it for this PR (which is already big and waiting on the `status:decision` milestone); I'd rather share the idea now so it can inform the design, and open it as a separate PR once this one lands, if you and the maintainers think it's useful.

**1. A thumbnail for each restorable revision**

Each snapshot is evaluated in a scratch session and rendered to a small picture, so you can recognise a save at a glance instead of by its save count.

[IMAGE fenetre-revisions-vignettes.png]

**2. "Compare with current"**

Picking a revision and pressing *Compare with current* computes exact booleans between that snapshot and the working model: unchanged material in grey, material added since then in green, material removed in red, with the volumes (here: +16 199 mm³, −7 748 mm³) and the bodies that changed. With *Show the differences in the 3D view* checked, the same overlay is drawn as a see-through ghost in the viewport, so you can orbit around it.

[IMAGE comparaison-revision1-vs-actuel.png]

**How it fits on top of this PR**

- Two commands, so it stays scriptable and reachable from the CLI and the control channel: `doc.revision.picture` (render one snapshot) and `doc.revision.overlay` (added / removed / common solids against the current model). No new data in the file: everything is derived from the snapshots this PR already stores.
- It reuses the existing body diff idea from `inspect.compare` and the thumbnail renderer; the ghost is drawn the same way as the edit-in-place context.

**Open points before it could be a real PR**

- Pictures and booleans currently run on the UI thread; they should move to a background job and be cached per revision.
- Whether thumbnails should be cached in the file (cheap to show, but more bytes per snapshot, which interacts with the 128 MB budget discussed here) or always recomputed.
- Hostile/huge snapshots: the overlay needs the same caps as the history itself.

Happy to adapt it to whatever shape the revisions/versioning decision takes (#5131, #14882, #5647).
