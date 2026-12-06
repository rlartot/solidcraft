#!/bin/bash
# Synchronise ~/claude/interface avec la branche claude/interface du fork (RL <-> thread cloud).
# Commite les modifs locales (CONSIGNES.md du Claude local), fusionne celles du cloud (RAPPORT.md), pousse.
set -u
cd "$(dirname "$0")"
G="git -c user.name=rlartot -c user.email=94693724+rlartot@users.noreply.github.com"
$G add -A
$G diff --cached --quiet || $G commit -qm "Interface: mise à jour depuis RL ($(date '+%F %H:%M'))"
$G fetch -q origin claude/interface || { echo "ECHEC fetch"; exit 1; }
if ! $G merge -q --no-edit origin/claude/interface; then
  echo "CONFLIT : $(git diff --name-only --diff-filter=U)"; $G merge --abort; exit 2
fi
[ "$(git rev-parse HEAD)" = "$(git rev-parse origin/claude/interface)" ] || $G push -q origin claude/interface || { echo "ECHEC push"; exit 1; }
git log -1 --format='OK %h %s'
