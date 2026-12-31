//! Pure-Rust reader for the Castle Master DOS database (`CMEDF`) and language
//! file (`CML*`).
//!
//! Mirrors the behaviour of the JS parser
//! (`C:\Modding\CastleMaster\web-release\castlemaster-vr\parser.js`) and the
//! Python prober (`tools\dos_probe\dump_areas_dos.py`). Golden tests in this
//! crate's `tests/` folder compare against `export_new` data.

pub mod apertures;
pub mod bin_img;
pub mod panel;
pub mod cell_movement;
pub mod connections;
pub mod dos_db;
pub mod fcl;
pub mod fcl_vm;
pub mod global_fcl;
pub mod lang;
pub mod objects;
pub mod route;
pub mod rules;
pub mod unpack;
pub mod ghosts;
pub mod riddles;

pub use dos_db::{rolling_xor_decrypt, parse_dos_db, map_ega_color, CastleDb, AreaHeader};
pub use lang::{read_lang_strings, resolve_area_name};
pub use objects::{
    FObject, GroupOp, TYPE_NAMES, world_coord, parse_area_objects, global_structure_ids,
    merge_global_objects, FORCED_GLOBAL_IDS,
};
pub use ghosts::{has_mapped_sensor, import_ghost_groups, SENSOR_GHOST_MAP};
pub use fcl::{parse_fcl, parse_fcl_raw, FclInstruction, Condition, OPCODE_NAMES};
pub use global_fcl::parse_global_conditions;
pub use fcl_vm::{execute_stream, FclState, FclEffects, AreaView, ObjState, CinematicGoto,
    VAR_SCORE, VAR_ENERGY, VAR_SHIELD, apply_spfx, spfx_lookup};
pub use connections::{ObjectConnection, parse_area_conditions, object_connections, parse_connection_blob};
pub use apertures::{is_aperture, area_apertures};
pub use riddles::{parse_castle_riddles, resolve_print, PrintTarget, Riddle, RiddleLine, RIDDLE_MSG_BASE, RIDDLE_OFFSET, RIDDLE_COUNT};