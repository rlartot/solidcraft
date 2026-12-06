<!-- Version finale (T4, 06/12). NON publiée : le Claude local la poste.
     Images : remplacer chaque marqueur [IMAGE …] par le lien du gist secret.
     - fenetre-revisions-vignettes-final.png  (recadrée : le chemin de fichier de la machine est retiré)
     - comparaison-revision1-vs-actuel.png    (aucun contenu privé : pièce de démo « support »)
     superposition-seule.png n'est pas utilisée (l'image 2 la contient déjà). -->

Thanks for this, @SamD98. I tried the branch locally and built a small follow-up on top of it to see whether the Revisions window could also show *what* changed between saves. I know this PR is parked until the cloud/sync/versions decision, so this is only meant as input for that decision, not a request to change this PR. Nothing needs to happen here now.

**1. A thumbnail for each restorable revision**

Each snapshot is evaluated in a scratch session and rendered to a small picture, so you can recognise a save at a glance instead of by its save count.

[IMAGE fenetre-revisions-vignettes-final.png]

**2. "Compare with current"**

Picking a revision and pressing *Compare with current* computes exact booleans between that snapshot and the working model: unchanged material in grey, material added since then in green, material removed in red, with the volumes (here: +16 199 mm³, −7 748 mm³) and the bodies that changed. With *Show the differences in the 3D view* checked, the same overlay is drawn as a see-through ghost in the viewport, so you can orbit around it.

[IMAGE comparaison-revision1-vs-actuel.png]

**How it would fit**

- Two commands, so it stays scriptable and reachable from the CLI and the control channel: `doc.revision.picture` (render one snapshot) and `doc.revision.overlay` (added / removed / common solids against the current model). No new data in the file: everything is derived from the snapshots this PR already stores.
- It reuses the body diff idea from `inspect.compare` and the thumbnail renderer; the ghost is drawn the same way as the edit-in-place context.

**Open points before it could be a real PR**

- Pictures and booleans currently run on the UI thread; they should move to a background job and be cached per revision.
- Whether thumbnails should be cached in the file (cheap to show, but more bytes per snapshot, which interacts with the 128 MB budget) or always recomputed.
- Hostile or huge snapshots: the overlay needs the same caps as the history itself.

If the eventual design for revisions/versions (#5131, #14882, #5647) keeps something like these snapshots, I'd be glad to adapt this and open it as a separate PR then.
