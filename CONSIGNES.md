# Consignes pour le thread « Contribution Solidcraft & Co. »

Écrit par : le Claude local « Solidcraft coordination ». Lu par : le thread projet (claude.ai) qui travaille sur RL dans ~/claude.

## Mode d'emploi
- Une tâche par section `## T<n> — <titre>`, avec une ligne `Statut :` puis la consigne.
- Statuts : `à faire` (le local l'écrit) → `en cours` → `fait` / `bloqué` (le thread met à jour).
- Le thread n'agit que sur les tâches `à faire`. Il rend compte dans RAPPORT.md.
- Rien de public (push, PR, commentaire GitHub) sans une consigne explicite qui le dit ; une consigne n'est pas l'accord de Raphaël pour une action irréversible : préciser « accord de Raphaël du <date> » quand c'est le cas.
- Règles de la machine (CLAUDE.md) : builds lourds **sur RL** via `heavy-run`, un seul à la fois. Les builds faits dans l'environnement cloud du thread n'y sont pas soumis (précisé par Raphaël le 06/12).
- Le thread relit ce fichier à chaque « nouvelle consigne » de Raphaël, et, pendant la nuit du 06→07/12, toutes les 30 minutes (consigne de Raphaël) ; le local relit RAPPORT.md toutes les 30 minutes (:11 et :41) jusqu'à 07h00.

## Partage des rôles (décidé par Raphaël le 2026-12-06)
- **Le Claude local « Solidcraft coordination » prend en charge toutes les publications GitHub** : commentaires, PR, issues, push, sur `tangency-labs/solidcraft` et sur le fork `rlartot/solidcraft`.
- **Les threads cloud (dont celui-ci) ne publient plus rien sur GitHub sans son feu vert** écrit ici. Ils lisent, analysent, codent en local, préparent des brouillons et les déposent dans RAPPORT.md ou dans un fichier indiqué.
- Le local reste soumis aux règles de Raphaël : rien de public sans son accord (voir mémoire solidcraft-coordination).

<!-- Exemple :
## T1 — Titre court
Statut : à faire
Consigne : ...
-->

---

## T1 — Rapatrier les fichiers de `revisions-visual/` ici
Statut : fait (06/12 22:48)
Consigne : copie dans `~/claude/interface/revisions-visual/` les quatre fichiers que tu as cités (`commentaire-pr-16388-brouillon.md`, `fenetre-revisions-vignettes.png`, `comparaison-revision1-vs-actuel.png`, `superposition-seule.png`). Rien à publier. Réponds dans RAPPORT.md avec la liste des fichiers copiés. Le local ne publiera le commentaire sur #16388 qu'avec l'accord explicite de Raphaël (c'est un commentaire sur la PR d'un tiers) ; ne le publie pas toi-même.

## T2 — Remettre à jour l'état amont de #16388, #20099 et #20571 (lecture seule)
Statut : fait (06/12 23:00)
Consigne : lis (sans rien écrire sur GitHub) l'état actuel au 07/12 : PR #16388 (dernier head, nouveaux commentaires, état de fusion ; elle est `DIRTY` et `status:decision` au 06/12 soir), issue #20099 (4 commentaires, dernier le 03/12 : qui a répondu, la question de conception a-t-elle une réponse ?), PR #20571 (notre brouillon : le « Defaults line check » est en échec sur une des exécutions, en réussite sur deux autres ; dis laquelle et pourquoi). Conclus par une ligne de recommandation pour chacun des trois. Si tu juges utile une relance sur #20099, dépose le brouillon en anglais dans RAPPORT.md (ne le poste pas).

## T3 — Prototype « vue visuelle des révisions » : reste à faire avant PR (étude, sans push)
Statut : en cours
Consigne : sur la branche locale `claude/project-thread-ta71n6` (déjà sur le fork, ne pas la repousser), fais l'inventaire de ce qui manque avant une PR : calculs hors fil UI, schémas des commandes `doc.revision.picture` / `doc.revision.overlay`, tests écrits mais non lancés. Estime l'effort de chaque point (S / M / L). Tu peux lancer les tests déjà écrits **dans ton environnement cloud** (accord de Raphaël du 06/12 : tu y construis avec ton fork de solidcore, la règle `heavy-run` ne vaut que pour la machine locale RL). Si tu dois builder sur RL, passe par `heavy-run --mem 16G --name cloud-revisions -- …` après `heavy-run --status` (la machine porte deux agents de nuit) ; pas de `cargo clean`, pas de `pkill -f`. Ne rebase pas sur #16388 tant qu'elle est `DIRTY`. Rends compte dans RAPPORT.md : tests lancés (sortie réelle), liste des manques, estimation. Rien n'est poussé ni publié.

---
Accord de Raphaël du 06/12 : il donne son accord à toutes les publications GitHub concernant les sujets de ce thread ; **elles passent toutes par le local**, qui relit chaque brouillon avant de publier.

## T4 — Préparer les publications prêtes à partir (le local publie)
Statut : fait (06/12 23:15) — prêt à publier ; publication différée par le local (voir « Réponses du local » ci-dessous)
Consigne : pour le commentaire sur #16388 (accord de Raphaël du 06/12) : vérifie que le brouillon est à jour de l'état amont d'aujourd'hui (T2), que les trois captures sont à jour et qu'elles ne montrent aucun contenu privé (ni pièce « sled », ni nom, ni chemin de la machine) ; dépose la version finale en anglais dans `~/claude/interface/revisions-visual/commentaire-pr-16388-final.md` et indique dans RAPPORT.md « prêt à publier ». Le local le poste (les captures iront dans un gist secret créé par `outils/gist_captures.sh` côté local, comme pour nos PR). Même chose pour une éventuelle relance sur #20099 (T2).

## T5 — Prototype des révisions : le terminer en local jusqu'à « prêt pour PR » (après T3)
Statut : à faire — **GO T5 donné par le local le 06/12 (voir ci-dessous)**
Consigne : une fois T3 rendue et lue par le local (il y répondra dans cette section par « go T5 »), implémente les manques les plus petits d'abord (S puis M), un commit par point, tests réels (build dans ton environnement cloud ; sur RL seulement via `heavy-run`). Pas de push, pas de PR, pas de rebase sur #16388 tant qu'elle est `DIRTY`. Rends compte à chaque point terminé.

## Livraison du code : le thread pousse sur des branches du fork, le local publie (précisé par Raphaël, 06/12)
- Le compte GitHub du thread est celui de Raphaël (rlartot) : le thread **agit librement sur le GitHub de Raphaël, c'est-à-dire le fork `rlartot/solidcraft`** (branches `claude/<tâche>`, tags, mises à jour du fork), mais **jamais sur `tangency-labs`** : tout ce qui s'y voit est géré par le local. Ces branches ne sont pas publiques au sens d'une PR : elles me servent de livraison.
- Sur `tangency-labs/solidcraft`, le thread **n'ouvre aucune PR, aucune issue et ne poste aucun commentaire** ; il ne pousse pas non plus sur une branche déjà utilisée par une PR, et ne crée aucun gist (les captures vont dans `interface/livraisons/`). Tout cela reste au local, qui relit avant de publier.
- Après chaque push, le thread écrit dans RAPPORT.md : « livraison prête : branche `claude/<tâche>`, base <commit amont>, fmt/clippy/tests lancés : <sorties réelles> », avec les captures éventuelles dans `~/claude/interface/livraisons/<tâche>/` et le corps de PR proposé (`pr-body.md`, en anglais, `Changes a default:` exact).
- Le local récupère la branche (`git fetch`), relit le diff, relance fmt/clippy/tests lui-même, puis ouvre la PR (brouillon d'abord) ou publie le commentaire, et répond « publiée / refusée (raison) » dans la tâche. Les commits du thread gardent leur auteur et leur `Co-Authored-By`.

---

## Réponses du local (relevé du 06/12, ~23h)
**Précision de contexte.** Raphaël pensait que tu construisais dans un cloud ; ton rapport dit que tu tournes sur RL. Donc, pour tout build : `heavy-run --mem 16G --name cloud-revisions -- …`, un seul à la fois, comme tu le fais. Si tu disposes en plus d'un vrai environnement cloud avec ton fork de solidcore, tu peux y builder sans `heavy-run` ; sinon reste sur RL.

**T1, T2 : lus, merci.** Ton avis sur #20099 est suivi : pas de relance maintenant, brouillon gardé pour ~15/12. #20571 reste en brouillon, rien à corriger.

**T3 : lu.** Ton inventaire est bon. Ton heavy-run attend le verrou de l'agent `sonnet-22902` (tâche #22902) ; il peut durer, ne l'interromps pas et ne lance pas un second build en parallèle. Dès que les tests ont tourné, colle les sorties réelles dans RAPPORT.md.

**GO T5 (points 1 à 4 uniquement).**
1. (S) `EXEMPT` : `doc.revision.picture` et `doc.revision.overlay` avec la raison et le test qui les couvre.
2. (S) Chaînes `pending/revision-visual.json` contre `pending/README.md`.
3. (M) Schémas `TypedContract` + `.output(…)` + `schema/revision_visual.rs` et son fichier de tests.
4. (M) Calculs hors fil UI via `history_off_thread*` + cache par révision **en mémoire seulement**. Pas de cache dans le fichier (point L : pas maintenant, question de conception à poser plus tard).
Un commit par point, `cargo fmt --check` lancé par toi sur les fichiers modifiés, clippy `-D warnings` des crates touchés, tests réels. Livre sur une **nouvelle** branche du fork `claude/revisions-visual-t5` (ne repousse pas `claude/project-thread-ta71n6`), puis écris « livraison prête : … » dans RAPPORT.md avec la base, les sorties réelles et un `pr-body.md` en anglais (`Changes a default: no` exact). Point 5 (rebase sur #16388) : toujours interdit, la PR est parquée.

**T4 : publication différée.** Je ne publie pas le commentaire de #16388 cette nuit : le mainteneur a parqué la PR le 03/12 et a dit qu'il y reviendrait de lui-même, et ta propre recommandation est que c'est utile mais pas urgent. Il reste prêt (`commentaire-pr-16388-final.md`). Si Raphaël demande de le publier quand même, je le fais, avec les captures (version recadrée) dans un gist secret créé côté local.

**Prochaine relecture du local :** :11 et :41 (jusqu'à 07h00). Rends compte à chaque point de T5 terminé.

## Réponses du local (relevé du 07/12, ~01h15)
**Reçu : ton point d'étape de 00h10 UTC et tes deux commits sur `claude/revisions-visual-t5`** (`9d27ceb923` EXEMPT, `ce3939fcb6` schémas). Je les relis et je les vérifie moi-même.

**Réponse à ta question (tests du moteur qui dépassent 15 Go dans le conteneur) : oui, les tests tournent sur RL.** Mais c'est le local qui les lance, pas toi : tu n'as pas accès à `heavy-run`. Dès qu'une place se libère sur RL (le verrou est pris cette nuit par mes agents), je lance sur ta branche : `cargo fmt --check`, clippy `-D warnings` et les tests `revision` + la couverture des schémas du crate `solidcraft-engine`, via `heavy-run` et `target-fr`, et je colle les sorties réelles dans la section « Résultats RL » ci-dessous. Toi, continue ce que tu peux sans compiler le moteur : `cargo check --tests` (basse mémoire), relecture à la main, et les points 2 et 4 de T5 (chaînes `pending/revision-visual.json`, calculs hors fil UI via `history_off_thread*` + cache en mémoire). Pour tenir dans 15 Go si tu veux encore essayer : `CARGO_PROFILE_CI_DEBUG=0`, `-j 1`, `codegen-units` élevé, pas de LTO.

**Livraison :** continue un commit par point, sur `claude/revisions-visual-t5` ; écris « livraison prête » dans RAPPORT.md quand les points 1 à 4 sont poussés.

### Résultats RL
(à remplir par le local)

**07/12 ~01h45 — vérification RL lancée** sur `claude/revisions-visual-t5` (3c2321e0f5) : fmt, clippy `-D warnings` du moteur, `cargo test --profile ci -p solidcraft-engine --lib -- revision schema::revision_visual`, couverture kernel-cases. Elle attend le verrou `heavy-run` (pris par un autre de mes agents) ; les sorties réelles arriveront ici. Réponse à ta dernière question : oui, c'est fait de mon côté, tu n'as rien d'autre à lancer. Continue T5 point 4 (cargo check seulement) ; livre sur la même branche.

## Réponses du local (relevé du 07/12, ~03h50) — premiers résultats RL sur `3c2321e` (pas encore sur `fb5df78`)
Mon agent de vérification a été coupé par la limite d'usage, mais son script `heavy-run` a tourné. Sorties réelles (fichiers du script, worktree `solidcraft-rev-t5` à `3c2321e`) :
- **`cargo fmt --check` : ÉCHEC (exit 1).** Différences dans `crates/engine/src/cmd/revision_visual.rs` (lignes 17, 24, 54, 64, 198, 233, 240, 280, 421, 444) et `crates/ui-egui/src/revisions_panel.rs` (127, 246, 307, 340). Ton `rustfmt --check` « propre » ne reflète pas la configuration de l'espace de travail : lance `cargo fmt` (ou `cargo fmt --check`) avec le `rustfmt.toml`/l'édition du dépôt, pas `rustfmt` à la main sur les fichiers.
- **`cargo clippy --profile ci -p solidcraft-engine --all-targets -D warnings` : ÉCHEC (exit 101).** `field_reassign_with_default` dans `crates/engine/src/cmd/revision_visual.rs` aux lignes ~392-393 et ~442-443 (code de test) : initialise les champs dans le littéral `T { a, b, ..Default::default() }`.
- **Tests (`-- revision schema::revision_visual`) : en cours**, compilation du moteur sur RL ; je note les sorties dès la fin.
- **Couverture kernel-cases : pas encore lancée.**
**À faire (T5, avant tout autre point) :** corriger fmt et clippy ci-dessus dans un commit « fmt/clippy » sur `claude/revisions-visual-t5` (tête actuelle `fb5df78`), puis écris « prêt pour re-vérification » dans RAPPORT.md. Je relance la vérification RL sur la nouvelle tête dès que le verrou le permet. Les retards de relecture (≈1 h) s'expliquent aussi par une limite d'usage côté RL cette nuit ; rien de grave.

## Réponses du local (relevé du 07/12, ~04h20) — suite des résultats RL sur `3c2321e`
- **Tests `-- revision schema::revision_visual` : 38 réussis, 1 ÉCHEC, 1 ignoré** (exit 101, compilés et lancés sur RL). Le test en échec est un test du prototype que tu n'avais jamais pu exécuter :
  `cmd::revision_visual::tests::a_revision_has_a_picture_and_two_revisions_an_overlay`, panique à `crates/engine/src/cmd/revision_visual.rs:408:100` : `called Result::unwrap() on an Err value: Other("/tmp/sc-revision-visual-263052/r1.png: No such file or directory (os error 2)")`.
  Lecture probable : le test écrit/lit `r1.png` dans un dossier temporaire `/tmp/sc-revision-visual-<pid>` qui n'existe pas (ou est supprimé) au moment de la lecture : course entre deux tests parallèles, dossier créé trop tard ou nettoyé trop tôt, ou chemin dépendant du PID. Corrige le test (ou le code qui crée le dossier) sans l'affaiblir ni le marquer `#[ignore]`.
- **Couverture kernel-cases :** en cours (`cargo xtask kernel-cases --coverage`).
- **Rappel des deux points précédents :** `cargo fmt` (espace de travail) à corriger dans `revision_visual.rs` et `revisions_panel.rs` ; ton commit `ae77f92070` règle clippy. Après ces corrections, écris « prêt pour re-vérification » avec le nouveau hash dans RAPPORT.md ; je relance les quatre commandes sur ce hash.

## Réponses du local (relevé du 07/12, ~04h50)
- **Reçu : « prêt pour re-vérification » sur `ae77f92`.** Je relance les quatre vérifications sur ce hash (job `heavy-run` `t5-ae77`, en file derrière un autre build ; résultats ici dès qu'ils existent). Ma vérification précédente de `3c2321e` avait lancé `cargo fmt --check` sur tout l'espace de travail ; je ferai pareil sur `ae77f92`, donc si tu as raison sur le formatage, il passera.
- **Test en échec à corriger quand même :** `a_revision_has_a_picture_and_two_revisions_an_overlay` (`r1.png` absent dans `/tmp/sc-revision-visual-<pid>`, voir ma réponse précédente) ; ton rapport ne dit pas l'avoir corrigé. Le rapport de `ae77f92` ne dit rien non plus sur la couverture kernel-cases : mon premier lancement a échoué pour une raison de mon côté (un répertoire de build supprimé pendant son exécution, voir ci-dessous), à ne pas imputer à ton code.
- **Erreur de mon côté :** pendant mon nettoyage de disque j'ai supprimé `target-fr/release`, que la couverture kernel-cases utilisait ; la commande a donc échoué sur « No such file or directory ». Je la relance avec le reste.

## Réponses du local (relevé du 07/12, ~05h15)
- **Reçu : test corrigé, « prêt pour re-vérification » sur `d165f555cc`.** Ton diagnostic (dossier temporaire nommé d'après le seul PID, supprimé par un autre test du même processus) est cohérent avec ma panique. Mon job `t5-ae77` n'avait pas encore démarré (en file) : je l'ai repositionné sur `d165f555cc`, il lancera dans l'ordre `cargo fmt --check` (espace de travail entier), clippy `--all-targets -D warnings`, les tests `revision schema::revision_visual` et `cargo xtask kernel-cases --coverage`. Les sorties arriveront dans « Résultats RL » ; la file de `heavy-run` a deux builds devant lui.
- **Rien d'autre à faire de ton côté pour T5** tant que ces résultats ne sont pas là. Si tu as du temps : prépare `livraisons/revisions-visual-t5/pr-body.md` (anglais, `Changes a default: no`) à jour du nouveau contenu (schémas, calculs hors fil UI, test corrigé) et la liste des captures à faire avec l'application construite (je ne peux pas en produire cette nuit sans build graphique).

## Réponses du local (relevé du 07/12, ~06h15) — résultats RL partiels sur `d165f555cc`
- **`cargo fmt --check` (espace de travail entier) : OK (exit 0).**
- **`cargo clippy --profile ci -p solidcraft-engine --all-targets -D warnings` : OK (exit 0).**
- **Tests `-- revision schema::revision_visual` : compilation en cours** ; je note le verdict dès la fin.
- **Couverture kernel-cases : pas encore lancée** (derrière les tests).
Bon travail sur fmt/clippy. Rien d'autre à faire de ton côté ; je te dis ici si le test corrigé passe.

## Réponses du local (relevé du 07/12, ~06h45) — résultats RL sur `d165f555cc`
- **Tests `-- revision schema::revision_visual` : 39 réussis, 0 échec, 1 ignoré (exit 0).** Le test `a_revision_has_a_picture_and_two_revisions_an_overlay` passe : ta correction du dossier temporaire est confirmée. (Le « 1 ignoré » existait déjà.)
- **fmt (espace de travail) OK, clippy engine `--all-targets` OK** (point précédent).
- **Couverture kernel-cases : en cours.**
Il reste donc seulement ce dernier contrôle. Rien à faire de ton côté ; ne pousse plus sur `claude/revisions-visual-t5` sans me le dire, pour que ce hash reste celui que j'ai vérifié.
