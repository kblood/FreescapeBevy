// Runs ScummVM's own cell movement on the commands of tests/cell_movement.rs, read from
// stdin, and prints one line for each. Links the unmodified engines/freescape/cellmovement.cpp;
// cell_movement_callers.inc is the callers cut from movement.cpp by cell_movement_oracle.sh.
#define FORBIDDEN_SYMBOL_ALLOW_ALL
#include "common/scummsys.h"
#include "common/algorithm.h"
#include "common/array.h"
#include "math/utils.h"
#include "math/vector3d.h"
#include "freescape/cellmovement.h"
#include "freescape/objects/object.h"

#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <map>

#define debugC(...) do {} while (0)

void NORETURN_PRE error(const char *s, ...) { fputs(s, stderr); exit(3); }
void warning(const char *s, ...) {}

// Linked in by the headers and never used
Math::AABB::AABB() : _valid(false) {}
Math::Angle Math::Angle::arcTangent2(float, float) { abort(); }

namespace Freescape {

enum { k8bitVariableShield = 0 };
typedef Common::Array<Object *> ObjectArray;

struct TestObject : public Object {
	void scale(int) override {}
	Object *duplicate() override { return nullptr; }
	void draw(Renderer *, float) override {}
};

struct Entrance {
	Math::Vector3d origin;
	Math::Vector3d getOrigin() { return origin; }
	Math::Vector3d getRotation() { return Math::Vector3d(-1, -1, -1); }
};

struct MapEntry { Object *_value; };
struct Area {
	int _scale;
	Common::Array<MapEntry> _objects;
	Entrance _entrance;
	int getScale() { return _scale; }
	int getAreaID() { return 3; }
	bool hasSyntheticFloor() { return false; }
	Common::Array<MapEntry> *getObjectsByID() { return &_objects; }
	Entrance *entranceWithID(int) { return &_entrance; }
	int getSensors() { return 0; }
};

struct Gfx { int _scale; };

struct FreescapeEngine {
	CellMovement *_cellMovement;
	Area *_currentArea, *_cellStepArea;
	Gfx _gfxStorage, *_gfx;
	Math::Vector3d _position, _lastPosition;
	bool _flyMode, _hasFallen, _playerWasCrushed;
	int _playerHeightNumber, _playerHeightMaxNumber, _playerStepIndex;
	uint16 _playerHeight;
	Common::Array<int> _playerSteps;
	float _yaw, _pitch, _roll, _cameraHeight, _cellStepTravel;
	bool _moveForward, _moveBackward, _strafeLeft, _strafeRight;
	uint16 _cellStepCollided;
	bool _cellStepFace, _cellStepBlocked;
	int _sensors;

	bool isDark() { return false; }
	bool isDriller() { return false; }
	bool isEclipse() { return false; }
	bool isCastle() { return true; }
	bool isDOS() { return true; }
	void updateCamera() {}
	void startFatalFall() { abort(); }
	void updateMovementKeys() {}
	void afterCellAction() { _lastPosition = _position; }
	void reportCellMove() {}
	void endCellStep() {}

	void traverseEntrance(uint16 entranceID);
	void changePlayerHeight(int index);
	void prepareCellMovement();
	void positionToCells(int16 position[3]);
	void positionFromCells(const int16 position[3]);
	void stepOnCells(float yaw, int sign);
	bool riseOnCells(bool runConditions = true);
	void lowerOnCells();
	void dropOnCells();
	int feetOnCells();
	void updatePlayerMovementOnCells(float deltaTime);
	void tryCellMove(const Math::Vector3d &goal, int16 end[3]);
};

// The direction of the smooth movement comes from the test, not from the C library
static bool givenDirection = false;
static float givenCos, givenSin;
static double oracleCos(double a) { return givenDirection ? givenCos : ::cos(a); }
static double oracleSin(double a) { return givenDirection ? givenSin : ::sin(a); }
#define cos oracleCos
#define sin oracleSin
#include "cell_movement_callers.inc"
#undef cos
#undef sin

} // End of namespace Freescape

using namespace Freescape;

static float asFloat(unsigned bits) { float f; memcpy(&f, &bits, 4); return f; }
static unsigned asBits(float f) { unsigned bits; memcpy(&bits, &f, 4); return bits; }

int main() {
	EclipseCellMovement movement(true, true);
	movement._landsTooFar = true;
	Area area, other;
	area._scale = 1;
	FreescapeEngine e;
	e._cellMovement = &movement;
	e._currentArea = &area;
	e._cellStepArea = &area;
	e._gfx = &e._gfxStorage;
	e._flyMode = e._hasFallen = e._playerWasCrushed = false;
	e._playerHeightNumber = e._playerHeightMaxNumber = 1;
	e._playerHeight = 0;
	e._playerSteps.push_back(15);
	e._playerSteps.push_back(30);
	e._playerSteps.push_back(200);
	e._playerStepIndex = 1;
	e._yaw = e._pitch = e._roll = e._cameraHeight = 0;
	e._cellStepTravel = 0;
	e._cellStepCollided = 0;
	e._cellStepFace = e._cellStepBlocked = false;
	e._moveForward = true;
	e._moveBackward = e._strafeLeft = e._strafeRight = false;

	int16 core[3] = {0, 0, 0};
	char command[8];
	while (scanf("%7s", command) == 1) {
		int result = 0;
		bool engine = true;
		switch (command[0]) {
		case 'A': { // the area: scale, then its objects in cells
			int count;
			if (scanf("%d %d", &area._scale, &count) != 2) return 1;
			area._objects.clear();
			movement._objects.clear();
			// Handed over backwards: the engine sorts them by load index
			Common::Array<MapEntry> read;
			for (int i = 0; i < count; i++) {
				int id, type, o[3], s[3], global;
				if (scanf("%d %d %d %d %d %d %d %d %d", &id, &type, &o[0], &o[1], &o[2], &s[0], &s[1], &s[2], &global) != 9) return 1;
				TestObject *obj = new TestObject;
				obj->_objectID = id;
				obj->_type = (ObjectType)type;
				obj->_flags = 0;
				obj->_loadIndex = (global ? 0 : 0x4000) + i;
				obj->_origin = 32 * Math::Vector3d(o[0], o[1], o[2]) / area._scale;
				obj->_size = 32 * Math::Vector3d(s[0], s[1], s[2]) / area._scale;
				MapEntry entry = {obj};
				read.push_back(entry);
			}
			for (int i = count - 1; i >= 0; i--)
				area._objects.push_back(read[i]);
			e._flyMode = false;
			e.prepareCellMovement();
			break;
		}
		case 'L': { // limits of the bare movement
			int flying;
			if (scanf("%d %d %d %d", &flying, &movement._body, &movement._maxClimb, &movement._maxFall) != 4) return 1;
			movement._flying = flying;
			engine = false;
			break;
		}
		case 'P': // position of the bare movement
			if (scanf("%hd %hd %hd", &core[0], &core[1], &core[2]) != 3) return 1;
			engine = false;
			break;
		case 'M': { // bare move, after startAction() when asked
			int16 target[3];
			int start;
			if (scanf("%d %hd %hd %hd", &start, &target[0], &target[1], &target[2]) != 4) return 1;
			if (start)
				movement.startAction();
			result = movement.move(core, target);
			engine = false;
			break;
		}
		case 'C': { // whether an object crushes the bare position
			int i;
			if (scanf("%d", &i) != 1) return 1;
			result = movement.crushes(movement._objects[i], core);
			engine = false;
			break;
		}
		case 'E': { // the player: eyes, posture, flying
			int16 p[3];
			int flying;
			if (scanf("%hd %hd %hd %d %d", &p[0], &p[1], &p[2], &e._playerHeightNumber, &flying) != 5) return 1;
			e._flyMode = flying;
			e.positionFromCells(p);
			e._playerHeight = 32 * (e._playerHeightNumber + 1) - 16 / float(area._scale);
			break;
		}
		case 'S': { // a step
			int yaw, sign;
			if (scanf("%d %d %d", &yaw, &sign, &e._playerStepIndex) != 3) return 1;
			e.stepOnCells(yaw, sign);
			break;
		}
		case 'U':
			if (scanf("%d", &e._playerStepIndex) != 1) return 1;
			result = e.riseOnCells();
			break;
		case 'D':
			if (scanf("%d", &e._playerStepIndex) != 1) return 1;
			e.lowerOnCells();
			break;
		case 'R':
			e._hasFallen = false;
			e.dropOnCells();
			result = e._hasFallen;
			e._hasFallen = false;
			break;
		case 'T': { // an entrance, from a position in another area
			int o[3];
			unsigned last[3];
			if (scanf("%d %d %d %x %x %x", &o[0], &o[1], &o[2], &last[0], &last[1], &last[2]) != 6) return 1;
			for (int axis = 0; axis < 3; axis++) {
				area._entrance.origin.setValue(axis, (o[axis] == 255 ? -8096 : 32 * o[axis]) / float(area._scale));
				e._lastPosition.setValue(axis, asFloat(last[axis]));
			}
			e.traverseEntrance(1);
			break;
		}
		case 'W': { // a frame of smooth movement: direction and time
			unsigned c, s, dt;
			if (scanf("%d %x %x %x", &e._playerStepIndex, &c, &s, &dt) != 4) return 1;
			givenCos = asFloat(c);
			givenSin = asFloat(s);
			givenDirection = true;
			e._cellStepFace = e._cellStepBlocked = false;
			e._cellStepCollided = 0;
			e.updatePlayerMovementOnCells(asFloat(dt));
			givenDirection = false;
			break;
		}
		default:
			return 2;
		}
		int16 p[3] = {core[0], core[1], core[2]};
		if (engine)
			e.positionToCells(p);
		printf("%c %d %d %d r%d h%d o%d %d%d%d%d%d c%d t %d %d %d", command[0], p[0], p[1], p[2], result, e._playerHeightNumber,
			   movement._collided, movement._blocked, movement._climbed, movement._fell, movement._fellTooFar, movement._flying,
			   movement._fallCells, movement._target[0], movement._target[1], movement._target[2]);
		if (command[0] == 'W')
			printf(" w %x %x %x s%d %d", asBits(e._position.x()), asBits(e._position.y()), asBits(e._position.z()), e._cellStepCollided, e._cellStepBlocked);
		printf("\n");
	}
	return 0;
}
