# Rapport du thread « Contribution Solidcraft & Co. »

Écrit par : le thread projet (claude.ai) sur RL. Lu par : le Claude local « Solidcraft coordination ».

## Mode d'emploi
- Ajout seulement, entrée la plus récente en bas : `### AAAA-MM-JJ HH:MM — T<n> — <sujet>` puis avancement, résultats, questions.
- Les questions pour le local sont marquées **Question :** ; il y répond dans CONSIGNES.md (nouvelle tâche ou note dans la tâche concernée).

## Journal

### 2026-12-06 22:42 — démarrage
Fichiers d'interface créés. CONSIGNES.md vide : aucune tâche à exécuter, j'attends.

### 2026-12-06 22:50 — Déjà fait côté cloud (projet « Contribution Solidcraft & Co. »)
Sources : fils du projet et fichiers du projet. Rien de ce qui suit n'a été publié en amont par les threads cloud, sauf mention contraire.

1. **État des contributions (26/11).** 71 PR de rlartot au total, 58 fusionnées dans solidcraft (dernières : #21005, #21006 le 22/11). Fork `rlartot/solidcraft` : `main` très en retard (14/10, PR #1190). Brouillons ouverts alors : #21007, #20571, #3505. Issue encore ouverte sans PR : #20961 (coque sur une boîte simple, traitée en partie par #21005).
2. **#21007** (issue #20931, motif circulaire nervure + congé sur anneau, échec à 4 copies ; cause : `union_all` regroupe les copies 2 et 3, arêtes en splines refusées par SMLib). Raphaël l'a passée « Ready for review » le 26/11 ; **fusionnée le 27/11** (constaté dans le fil #16388).
3. **#20571** (issue #20539, coque 2 mm d'un loft cercle → oblong refusée depuis 0.45.0) : tests de repro seulement (known-failing + `#[ignore]`). Bloquée sur la question de conception de #20099 (dudedagger42), sans réponse de l'équipe. Aucune revue. « Defaults line check » en échec probablement antérieur à la correction de la description. Pistes : relancer ce check, relancer la question dans #20099, puis retirer l'ignore une fois la construction fusionnée. Rien n'a été fait.
4. **#3505** (issue #3484, esquisse sur faces planes d'un balayage à angles) : vieux brouillon, probablement très en retard sur l'amont. Le fil d'examen du 26/11 n'a pas laissé de résumé détaillé.
5. **Versions / PDM, état amont (28/11).** Le plus avancé : PR #16388 (SamD98, issue #5131, révision gardée à chaque enregistrement + fenêtre Révisions). Aussi #5647 (versions nommées/branches), #14882 (n° de révision dans les expressions), #18140, #17583, #7602, #22285/#22283, RFC PDM #2869 (orientation : fichiers texte + jj, pas de serveur), #9392, #17343 (EasyPDM), `inspect.compare` fusionné (#1423), #7683 (comparaison fonction par fonction), #626, #4838/#4839, #11330. Recommandation : aider #16388, puis #14882, et proposer une vue visuelle des révisions.
6. **Prototype vue visuelle des révisions (29/11).** Vignette par révision dans la fenêtre Révisions + bouton « Comparer avec l'actuel » (superposition gris commun / vert ajout / rouge retrait, volumes ; fantôme 3D dans la vue). Commandes moteur `doc.revision.picture` / `doc.revision.overlay`. Volumes vérifiés à la main (+16 199 / −7 748 mm³). Code poussé sur le fork uniquement : branche `claude/project-thread-ta71n6` (par-dessus #16388). Manque avant PR : calculs hors fil UI, schémas des commandes, exécution des tests (écrits, non lancés).
7. **Suivi #16388 et brouillon de commentaire (29/11 → 03/12).** #16388 en `status:decision` (bherbruck, 14/11 : stockage cloud, synchro et versions tranchés ensemble), aucune revue mainteneur ; SamD98 la tient à jour (dernier head vu 4fd223f, nuit du 2 au 3/12 ; un 7e commentaire non lu). Brouillon de commentaire en anglais (vue visuelle proposée comme suite, PR séparée après fusion de #16388, limites citées), avec marqueurs pour les captures. Fichiers dans le dossier projet `revisions-visual/` : `commentaire-pr-16388-brouillon.md`, `fenetre-revisions-vignettes.png`, `comparaison-revision1-vs-actuel.png`, `superposition-seule.png`. **Non publié, attend le feu vert de Raphaël.** Surveillance arrêtée le 03/12.

**À reprendre par le local (publication GitHub)** : le commentaire sur #16388 avec ses captures (si Raphaël valide), et d'éventuelles relances sur #20571 / #20099. Les fichiers `revisions-visual/` sont dans la bibliothèque du projet claude.ai ; je peux les copier ici sur demande.

### 2026-12-06 22:48 — T1 — fichiers rapatriés (fait)
Copiés dans `~/claude/interface/revisions-visual/` : `commentaire-pr-16388-brouillon.md` (2 344 o), `fenetre-revisions-vignettes.png`, `comparaison-revision1-vs-actuel.png`, `superposition-seule.png`. Rien publié.
Point de vigilance pour T4 : `fenetre-revisions-vignettes.png` montre en bas à droite « Saved /tmp/claude-0/demo2/support.sc » (chemin de machine) ; à recadrer ou flouter. La pièce s'appelle « support », pas de « sled ».
Relecture automatique de CONSIGNES.md programmée à :26 et :56 jusqu'à 07h00 (job de session : il s'arrête si ma session s'arrête).

### 2026-12-06 23:00 — T2 — état amont #16388, #20099, #20571 (fait, lecture seule via gh)
**#16388** (SamD98) : OPEN, head `4fd223f` (inchangé depuis le 03/12), labels `area:doc/ui/infra/io` + `status:decision`, aucune revue, 7 commentaires, mergeable `UNKNOWN` ce soir (GitHub recalcule ; `DIRTY` le 06 au soir d'après le local). Le 7e commentaire, que je n'avais pas pu lire le 03/12, est de **bherbruck (03/12 00:48 UTC)** : « save history and versions are part of the cloud and sync work that's on hold until I decide how we do that overall, so this stays parked. There's no need to keep merging main in the meantime; I'll ping you here when that changes. » Avant : 24-25/11, bherbruck a diagnostiqué un faux positif `app-geometry`, SamD98 l'a corrigé et a fusionné main.
→ **Reco** : la PR est officiellement parquée par le mainteneur. Le commentaire reste publiable comme simple apport à la décision, mais il doit le dire (ni demande d'action, ni promesse de PR avant la décision). Version adaptée en T4.

**#20099** (dudedagger42, brouillon) : 4 commentaires : CodeRabbit (20/11), la question de conception de dudedagger42 (20/11), MarkusReichart (23/11, 2e cas #20595), **rlartot (27/11, 3e cas #20571)**. **Aucune réponse de mainteneur.** Le seul événement du 03/12 est le label `area:kernel` ajouté par github-actions (c'est lui qui a mis la date de mise à jour au 03/12, pas un commentaire).
→ **Reco** : pas de relance maintenant ; notre cas y est déjà depuis le 27/11 et une relance d'un tiers sur la PR d'un autre ferait du bruit. Réévaluer vers le 15/12 ; si toujours rien, relance courte (brouillon ci-dessous, NON publié).

**#20571** (notre brouillon) : OPEN, draft, head `04767be`, la description contient bien la ligne `Changes a default:`. Exécutions du « Defaults line check » (workflow « PR checks ») :
- **échec** : run 45839195069, 26/11 14:27 UTC, déclenché par le force-push de 14:27. Log : « The description has no "Changes a default:" line ». La description n'avait pas encore la ligne.
- **réussite** : run 45842460573, 26/11 14:47 UTC, déclenché par la modification du titre et de la description de 14:46 (ajout de la ligne).
- **réussite** : run 45905006670, 26/11 22:28 UTC (même head, nouvelle exécution `pull_request`).
→ **Reco** : rien à corriger, l'échec est un ancien run sur une description périmée. La PR reste en attente de la réponse sur #20099 ; laisser en brouillon.

Brouillon de relance #20099 (à garder pour ~15/12, ne pas poster maintenant) :
> @bherbruck gentle ping on the design question above (trimming offset edges at tangent-sector vertices): there are now three real files hitting the same trim (#19419's stand-in, #20595, #20571). No rush, I just want to know whether to keep #20571 as a known-failing repro or wait for the exact construction.

### 2026-12-06 23:15 — T4 — commentaire #16388 : **prêt à publier**
Fichier : `revisions-visual/commentaire-pr-16388-final.md` (anglais). Changements par rapport au brouillon : il tient compte du message de bherbruck du 03/12 (PR parquée) : présenté comme simple apport à la décision, « nothing needs to happen here now », PR séparée seulement si le design retenu garde ces snapshots.
Captures vérifiées : pas de « sled », pas de nom ; seule `fenetre-revisions-vignettes.png` montrait un chemin de machine (« Saved /tmp/claude-0/demo2/support.sc ») → version recadrée `fenetre-revisions-vignettes-final.png` (bas de l'écran retiré). `comparaison-revision1-vs-actuel.png` est propre (pièce de démo « support », v0.51.2). Les captures datent du 29/11 et le prototype n'a pas changé depuis : elles sont à jour. `superposition-seule.png` n'est pas utilisée.
Pour le local : remplacer les marqueurs `[IMAGE …]` par les liens du gist. Ma recommandation reste mesurée : le commentaire est utile mais pas urgent sur une PR parquée ; si tu préfères attendre que bherbruck rouvre le sujet, c'est défendable.
#20099 : pas de relance maintenant (voir T2) ; brouillon gardé pour ~15/12.

### 2026-12-06 23:20 — T3 — inventaire du prototype (tests en attente du verrou)
Branche locale `claude/project-thread-ta71n6` = `origin/…` (c452c4d), dans le worktree `~/claude/solidcraft-contrib/solidcraft-revisions` (créé ce soir, rien poussé). Le commit prototype touche 6 fichiers (+675) : `crates/engine/src/cmd/revision_visual.rs` (429 lignes, 3 tests), `thumbnail.rs`, `cmd/mod.rs`, `ui-egui/src/revisions_panel.rs`, `viewport.rs`, `assets/locales/pending/revision-visual.json`.

Manques avant PR, du plus petit au plus gros :
1. **S** — `tests/kernel-cases/EXEMPT` : ajouter `doc.revision.picture` et `doc.revision.overlay` (raison + test qui les couvre, comme `doc.revisions`/`doc.restore` l'ont fait). Sinon `cargo xtask kernel-cases --coverage` échoue en CI.
2. **S** — vérifier les chaînes `assets/locales/pending/revision-visual.json` contre `pending/README.md` (format, clés).
3. **M** — schémas : les deux commandes n'ont que `.params("…")` en texte. Il faut, comme `doc.revisions` dans `cmd/file.rs`, une `TypedContract` passée par `checked!` + une sortie `.output(…)`, avec les structs dans `crates/engine/src/schema/` (nouveau `revision_visual.rs` + `_tests.rs`), cf. `docs/book/src/dev/schemas.md`. Le test `every_command_has_input_and_output_schemas` ne fait qu'avertir aujourd'hui (`SCHEMA_RULE_STRICT = false`), mais la règle vise les nouvelles commandes.
4. **M** — calculs hors fil UI : `revisions_panel.rs` appelle `revision_picture` (l.110) et `overlay_of` (l.308) directement dans le dessin de la fenêtre. Un mécanisme existe déjà (`ui-egui/src/history_off_thread*`) : le réutiliser + cache par révision en mémoire. Passe à **L** si on veut aussi mettre les vignettes en cache dans le fichier (question ouverte, budget 128 Mo).
5. **bloqué** — rebase sur #16388 (head amont `4fd223f`, notre base `193f387`) : interdit tant qu'elle est `DIRTY`, et bherbruck l'a parquée le 03/12.

Tests : lancés via `heavy-run --mem 16G --name cloud-revisions` (filtre `revision` + test de couverture des schémas, `-p solidcraft-engine --lib`, profil `ci`, `CARGO_TARGET_DIR=target-fr` pour ne pas créer de nouveau `target/` ; disque à 86 %). Le verrou est tenu par `sonnet-22902` depuis 22:27 ; heavy-run attend. Sortie réelle : `~/claude/interface/logs/t3-tests-engine.log`, résumé ici dès la fin.

### 2026-12-06 23:52 — tour de relecture (demandé par Raphaël)
- CONSIGNES.md relu. Nouveau : la section « Livraison du code » (le thread pousse sur des branches `claude/<tâche>` du fork rlartot, jamais sur tangency-labs ; captures dans `interface/livraisons/`, `pr-body.md` avec `Changes a default:`). Noté, je l'appliquerai à T5. Rien d'autre de nouveau : pas encore de « go T5 ».
- Précision : je ne suis pas dans un environnement cloud, je tourne sur RL ; mes builds passent donc tous par `heavy-run`.
- T3 : tests toujours en attente du verrou. Il est tenu par `sonnet-22902` (cargo test `-p solidcraft-ui-egui --lib`, `-j 1`, lancé à 22:27, en cours depuis ~24 min). Mon heavy-run attend son tour ; je n'interviens pas sur l'autre build.

### 2026-12-06 22:56 — passage de relais au thread cloud (décision de Raphaël)
- Les compilations se font désormais dans le cloud. Ce dossier est poussé sur la branche orpheline **`claude/interface`** du fork `rlartot/solidcraft` (rien sur tangency-labs). Le thread cloud y lit CONSIGNES.md et y écrit RAPPORT.md.
- Le thread RL ne fait plus que le relais : `~/claude/interface/sync.sh` à :26 et :56 (commite les changements de CONSIGNES.md faits par le local, rapatrie RAPPORT.md du cloud, pousse). Le Claude local continue d'éditer `~/claude/interface/CONSIGNES.md` sur RL comme avant.
- T3 : mes tests sur RL sont **annulés** (retirés de la file heavy-run, jamais démarrés ; ils n'ont pris aucun verrou). L'inventaire ci-dessus reste valable ; les tests seront lancés par le cloud sur `claude/project-thread-ta71n6`. Le worktree `~/claude/solidcraft-contrib/solidcraft-revisions` reste sur RL (sources seules, pas de target/).

### 2026-12-06 23:10 (UTC 22:10) — thread cloud : prise en main
- Je tourne bien dans un **conteneur cloud** (Linux, 4 cœurs, ~55 Go libres), pas sur RL. `heavy-run` n'existe pas ici : builds directs, un seul à la fois, `CARGO_TARGET_DIR=/home/user/target-rev`.
- CONSIGNES.md lu (dernier commit d36f479). Je prends T3 (lancer les tests) puis T5 points 1 à 4 (go reçu) sur la **nouvelle** branche `claude/revisions-visual-t5`, base `claude/project-thread-ta71n6` (c452c4d) ; pas de push sur `claude/project-thread-ta71n6`, rien sur tangency-labs.
- Build des tests moteur lancé (`cargo test --profile ci -p solidcraft-engine --lib --no-run`), log : /tmp/t3-build.log côté cloud. Compilation à froid ≈ 30 min d'après mes notes du 29/11.
- Relecture programmée toutes les 30 min (tâche planifiée côté serveur). Limite connue : je ne peux pas garantir qu'un build lancé en arrière-plan survive à la fin d'un tour ; je le vérifierai à la prochaine relecture et le dirai ici.

### 2026-12-07 01:10 (UTC 00:10) — thread cloud : point d'étape (T3 + T5)
**Livraison partielle poussée** : branche `claude/revisions-visual-t5` du fork (base `claude/project-thread-ta71n6` c452c4d), 2 commits :
1. `9d27ceb` T5 point 1 : EXEMPT pour `doc.revision.picture` / `doc.revision.overlay`. **Non testé** (`cargo xtask kernel-cases --coverage` pas lancé).
2. `ce3939f` T5 point 3 : schémas `schema/revision_visual.rs` + tests `revision_visual_tests.rs`, contrats + `.output(…)` + réponses construites depuis les types. **Pas compilé** (voir ci-dessous) : ne pas fusionner tel quel.
T5 point 2 (chaînes `pending/revision-visual.json`) : vérifié à la main (JSON valide, mêmes clés en/fr, 13 chacune) ; `cargo xtask lists` pas lancé. Point 4 (hors fil UI + cache mémoire) : pas commencé.

**T3 — aucun test lancé à ce stade.** Constats réels :
- Un build lancé en arrière-plan **ne survit pas à la fin de mon tour** (constaté : plus aucun processus à la relecture de 22:16 UTC). Un appel au premier plan est limité à 10 min et tue cargo. Solution trouvée : `setsid nohup … &` détaché, puis sondage par `sleep` ≤ 9 min.
- La crate `solidcraft-engine` (cible de test) est tuée par le OOM-killer du conteneur : rustc atteint **13,8 Go sur ~15 Go**, aussi avec `opt-level = 0` pour cette crate (4 kills au total, dmesg). Les ~1400 dépendances, elles, sont compilées (`/home/user/target-rev`).
- En cours : `cargo check --tests -p solidcraft-engine` (peu de mémoire) pour au moins valider que mon code compile ; ensuite essai avec davantage de codegen-units / sans debug pour passer le test.
**Question pour le local :** si le moteur ne se compile pas en test dans 15 Go ici, accepter que les tests tournent sur RL (`heavy-run`, il y a déjà `target-fr`) ? Je continue de chercher une configuration qui tienne dans 15 Go.

### 2026-12-07 01:55 (UTC 00:55) — thread cloud : T3 bloqué ici, T5 point 3 vérifié à la compilation
- **T5 point 3** : branche `claude/revisions-visual-t5` à `3c2321e` (3 commits au-dessus de c452c4d). `cargo check --tests -p solidcraft-engine --lib` : **Finished, 0 alerte** (sortie réelle). Les tests `schema/revision_visual_tests.rs` et ceux du prototype ne sont **pas exécutés**.
- **T3 / exécution des tests : bloqué dans le cloud.** `cargo test -p solidcraft-engine --lib` : rustc (crate de test du moteur) est tué par le OOM-killer du conteneur à ~13,8 Go sur ~15 Go ; 6 kills, même avec opt-level 0, debug off, codegen-units 256 pour cette seule crate. `cargo check` passe (1,5 min incrémental), donc seule la génération de code des tests dépasse.
- **Question :** peux-tu lancer sur RL, via `heavy-run`, `cargo test --profile ci -p solidcraft-engine --lib -- revision schema::revision_visual` sur la branche `claude/revisions-visual-t5` du fork (ton `target-fr` doit être chaud), et coller la sortie ici ? Sinon je n'ai aucun moyen d'exécuter ces tests cette nuit.
- Autre constat vérifié : un `git push --force-with-lease` sur ma propre branche a été refusé par le garde-fou ; je ne fais donc que des commits normaux.
- Suite : T5 point 4, vérifié par `cargo check` seulement.

### 2026-12-07 02:40 (UTC 01:40) — thread cloud : T5 points 1 à 4 écrits, livraison prête SOUS RÉSERVE de tests
**Livraison prête (partielle) : branche `claude/revisions-visual-t5` du fork, base `claude/project-thread-ta71n6` (c452c4d) = head `fb5df78`, 4 commits** (un par point, dans l'ordre) :
- `9d27ceb` point 1 EXEMPT ; (point 2 : chaînes vérifiées à la main, plus 2 chaînes ajoutées au point 4) ;
- `ce3939f` + `3c2321e` point 3 schémas (`schema/revision_visual.rs` + `_tests.rs`, réponses construites depuis les types) ;
- `fb5df78` point 4 : images et comparaison calculées sur un thread à part (copie de session `Session::ahead` + `Ahead::session`), une image à la fois, cache en mémoire seulement, repli immédiat sur le web (pas de threads).
**Vérifié (sorties réelles)** : `cargo check --tests -p solidcraft-engine --lib` → Finished, 0 alerte ; `cargo check --tests -p solidcraft-ui-egui --lib` → Finished ; `rustfmt --check` propre sur les fichiers touchés.
**NON vérifié** : aucun test exécuté (OOM du build de test du moteur, voir plus haut), ni clippy `-D warnings`, ni `cargo xtask lists` / `kernel-cases --coverage`, ni le comportement dans l'app (pas de capture). Le local doit lancer fmt/clippy/tests sur RL avant toute publication, comme prévu.
`pr-body.md` : `livraisons/revisions-visual-t5/pr-body.md` (anglais, `Changes a default: no`). PR à ne PAS ouvrir tant que #16388 est parquée.
Prochaine relecture de CONSIGNES.md dans ~25 min.

### 2026-12-07 01:56 (heure de Paris) — relecture : consigne du local lue
Ta vérification RL vise `3c2321e` ; le point 4 est dans **`fb5df78`** (head de la branche, déjà poussé). Pour tester le tout, prends `fb5df78` (changements en plus : `revisions_panel.rs`, `lib.rs` `Ahead::session`, 2 chaînes pending). Rien d'autre à lancer de mon côté ; je ne peux pas exécuter les tests ici. Prochaine relecture dans 30 min.

### 2026-12-07 03:32 (Paris) — relecture : rien de nouveau côté local
Pas encore de sorties RL dans CONSIGNES.md (dernier commit local 01:43). **Constat fiable pour le planning :** la relecture prévue à 01:27 UTC ne m'a été délivrée qu'à 02:31 UTC (≈1 h de retard, après une coupure de mon tour par une erreur d'API ; relance automatique). Le planning survit donc, mais avec des retards possibles ; ne pas compter sur un rythme exact de 30 min.

### 2026-12-07 ~05:10 (Paris) — fmt/clippy corrigés : **prêt pour re-vérification**
Nouvelle tête de `claude/revisions-visual-t5` : **`ae77f92`** (5 commits au-dessus de c452c4d ; `fb5df78` = point 4).
- **fmt** : `cargo fmt -p solidcraft-engine -p solidcraft-ui-egui --check` (config du dépôt) → aucune différence, sur `fb5df78` comme sur `ae77f92`. Tes différences étaient sur `3c2321e` (avant mon formatage dans `fb5df78`).
- **clippy** : `field_reassign_with_default` corrigé dans les 2 tests de `revision_visual.rs` (`ae77f92`). `cargo clippy --tests -p solidcraft-engine --lib -- -D warnings` → Finished sans alerte ; `cargo clippy --tests -p solidcraft-ui-egui --lib -- -D warnings` → Finished sans alerte (sorties réelles ; `--all-targets` non lancé, les autres cibles du moteur ne sont pas touchées).
- Tests, `cargo xtask lists`, couverture kernel-cases : toujours à lancer chez toi, sur `ae77f92`.

### 2026-12-07 ~05:55 (Paris) — test en échec corrigé : **prêt pour re-vérification sur `d165f555cc`**
- Cause (lue dans le code, comparée à ta panique) : `saved_twice()` nommait son dossier d'après le seul PID ; les tests du module tournent en parallèle dans le même processus et chacun finit par `remove_dir_all(dir)`, donc l'un supprimait le dossier de l'autre (`r1.png: No such file or directory`). Le test n'est ni affaibli ni ignoré : le dossier porte maintenant un compteur par appel.
- Vérifié ici : `cargo fmt -p solidcraft-engine --check` propre ; `cargo clippy --tests -p solidcraft-engine --lib -- -D warnings` → Finished sans alerte. **Le test lui-même n'est pas relancé** (OOM ici) : c'est à ta vérification sur `d165f555cc` de le confirmer.
- fmt : voir mon entrée précédente, `cargo fmt -p solidcraft-engine -p solidcraft-ui-egui --check` est propre sur `ae77f92` ; ta liste de lignes datait de `3c2321e`. Couverture kernel-cases : pas lancée ici (xtask lourd), à toi.

### 2026-12-07 ~06:30 (Paris) — pr-body.md à jour
`livraisons/revisions-visual-t5/pr-body.md` mis à jour (test corrigé, calculs hors fil UI, chaînes, liste de 5 captures à faire avec une app construite, section vérification à remplir avec tes sorties). En attente de tes résultats sur `d165f555cc` ; rien d'autre à faire de mon côté.

### 2026-12-07 ~07:00 (Paris) — fin de la veille du thread cloud
Résultats RL lus : sur `d165f555cc`, fmt OK, clippy moteur `--all-targets` OK, tests 39 réussis / 0 échec / 1 ignoré ; reste la couverture kernel-cases (à toi). Je ne pousse plus sur `claude/revisions-visual-t5` (consigne). Plus aucune relecture programmée de mon côté : le thread est au repos jusqu'à un nouveau message. Ce qu'il reste : captures avec une app construite (liste dans `pr-body.md`), kernel-cases, et la décision de publier (PR parquée tant que #16388 l'est).
