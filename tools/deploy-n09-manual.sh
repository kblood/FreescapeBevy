#!/usr/bin/env bash
# Manuel N09-deploy af FreescapeBevy (strafe-fix 79bf4f8 + world-Z-flip 26d54f6).
# KOER PAA N09: abn en terminal (Ctrl+Alt+T) og saet al teksten ind i en gang.
# Kilde: git bundle af den committede historik fra 26d54f6. En ren clone verificerer
# commit + blob-hashs med gits egne indholds-hashs (uafhaengigt af filhosten).
set -euo pipefail
BUNDLE_SHA=30e46c209d853c117b9061edc6d6fe1cb2a151cbf0472c95240ce428fbbfb371
MAIN_BLOB=34c58980c78910f125c115c9721002fb11fa487c
GEOM_BLOB=512e78fa42f27403ba21fe808be24b6756102118
SRC=/home/caldor/Games/FreescapeBevy/build/crates/freescape-engine/src

echo "[1/6] Henter kilde-bundle ..."
curl -fL "https://tmpfiles.org/dl/wuArPoVeoDxq/freescape_turn53.zip" -o /tmp/freescape_turn53.bundle
echo "$BUNDLE_SHA  /tmp/freescape_turn53.bundle" | sha256sum -c -
command -v git >/dev/null || { echo "FEJL: git mangler"; exit 1; }

echo "[2/6] Verificer commit 26d54f6 + fil-hashs ..."
rm -rf /tmp/freescape_src
git clone -q /tmp/freescape_turn53.bundle /tmp/freescape_src
git -C /tmp/freescape_src log --oneline -1 26d54f6
test "$(git -C /tmp/freescape_src rev-parse 26d54f6:crates/freescape-engine/src/main.rs)" = "$MAIN_BLOB"
test "$(git -C /tmp/freescape_src rev-parse 26d54f6:crates/freescape-engine/src/geom.rs)" = "$GEOM_BLOB"

echo "[3/6] Sikkerhedskopi + indsæt de to nye filer ..."
cd "$SRC"
[ -f main.rs.bak-turn53 ] || cp main.rs main.rs.bak-turn53
[ -f geom.rs.bak-turn53 ] || cp geom.rs geom.rs.bak-turn53
git -C /tmp/freescape_src checkout 26d54f6 -- crates/freescape-engine/src/main.rs crates/freescape-engine/src/geom.rs
cp /tmp/freescape_src/crates/freescape-engine/src/main.rs main.rs
cp /tmp/freescape_src/crates/freescape-engine/src/geom.rs geom.rs
test "$(git hash-object main.rs)" = "$MAIN_BLOB"
test "$(git hash-object geom.rs)" = "$GEOM_BLOB"

echo "[4/6] Bygger (et par minutter) ..."
cd /home/caldor/Games/FreescapeBevy/build
cargo build --release -p freescape-engine --no-default-features --features x11

echo "[5/6] Test + installér ..."
cargo test --workspace 2>&1 | tail -8
cd /home/caldor/Games/FreescapeBevy
[ -f freescape-engine.bak-turn53 ] || cp freescape-engine freescape-engine.bak-turn53
cp build/target/release/freescape-engine freescape-engine

echo "[6/6] Verificér ..."
./freescape-engine --smoke | tail -3
./freescape-engine --smoke-spawn-audit | tail -2
echo "FÆRDIGT! Start spillet fra desktop-genvejen (KDE-dialog: 'Tillad opstart' hvis den popper)."
