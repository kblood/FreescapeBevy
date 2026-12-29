#!/bin/sh
# Builds ScummVM's cell movement for tests/cell_movement.rs.
# usage: CXX=g++ cell_movement_oracle.sh <scummvm source, configured> <output directory>
set -e
here=$(cd "$(dirname "$0")" && pwd)
src=$1/engines/freescape
mkdir -p "$2"
cut_function() { # from the line that starts with $1 to the closing brace
	awk -v from="$1" 'index($0, from) == 1 { on = 1 } on { print } on && /^}/ { exit }' "$src/movement.cpp"
}
{
	for f in "int toCells(" "int16 toUnits(" "CellObject toCellObject(Object *obj, int scale) {"; do cut_function "$f"; done
	for f in traverseEntrance changePlayerHeight prepareCellMovement positionToCells positionFromCells \
		stepOnCells lowerOnCells dropOnCells updatePlayerMovementOnCells tryCellMove; do
		cut_function "void FreescapeEngine::$f("
	done
	cut_function "bool FreescapeEngine::riseOnCells("
	cut_function "int FreescapeEngine::feetOnCells("
} > "$2/cell_movement_callers.inc"
${CXX:-g++} -std=gnu++11 -O1 -w -static -DHAVE_CONFIG_H -DWIN32 -DSDL_BACKEND -DUSE_SDL2 $EXTRA_FLAGS \
	-I"$2" -I"$1" -I"$1/engines" \
	"$here/cell_movement_oracle.cpp" "$src/cellmovement.cpp" \
	"$1/math/vector3d.cpp" -o "$2/oracle.exe"
