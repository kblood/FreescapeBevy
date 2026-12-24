//! Portal aperture detection (milestone 3, P0).
//!
//! Field notes §4 (`castle-master-field-notes.md`): Castle Master paints a
//! hole **black** in two ways — index `0` is the key colour (never drawn, so
//! the face is transparent) and index `1` resolves to `#000000` in the DOS
//! palette (drawn; used by type-3 "window" panels). **Masonry is never black**,
//! which makes "every face colour is 0 or 1" a reliable test for *this object
//! is an opening* — the surface a stencil portal's mask goes on.
//!
//! Validated against real CMEDF data by `tools/portal_aperture_probe.mjs`:
//! 530 all-black geometric objects out of 2092, type-3 rectangles dominating
//! (350 "window panels"), and only 17/2092 type-1 cubes black — confirming
//! masonry is not black. 265 of the 275 GOTO connection objects are themselves
//! all-black, so the trigger and the opening are usually the *same* object;
//! the field notes' a8/o11-vs-a8/o17 and a30/o6-vs-a30/o8 pairs are the
//! exception where a separate black pane sits beside a non-black trigger.
//!
//! This module is data-only (no Bevy, no rendering). The engine correlates
//! these apertures with the navigation graph (`connections.rs`) when it places
//! portals in milestone 3.

use crate::objects::FObject;

/// True if `o` is a geometric object (type `1..=14`) whose every face colour is
/// black (index `0` = key/transparent, `1` = `#000000`). These are the portal
/// aperture candidates — the openings you look through.
///
/// Types with no colours (0 entrance, 2 sensor, 15 group) are never apertures;
/// an object with any non-black face (masonry, index ≥ 2) is not an opening.
pub fn is_aperture(o: &FObject) -> bool {
    (1..=14).contains(&o.obj_type)
        && !o.colors.is_empty()
        && o.colors.iter().all(|&c| c <= 1)
}

/// Ids of every aperture object in an area, in object order.
pub fn area_apertures(objects: &[FObject]) -> Vec<u8> {
    objects.iter().filter(|o| is_aperture(o)).map(|o| o.id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal geometric object for logic tests (FObject has no constructor;
    /// only the fields `is_aperture` reads are meaningful here).
    fn obj(obj_type: u8, colors: &[u8]) -> FObject {
        FObject {
            obj_type,
            flags: 0,
            id: 0,
            pos_units: [0; 3],
            size_units: [0; 3],
            colors: colors.to_vec(),
            ordinates: vec![],
            child_ids: vec![],
            offset1: [0; 3],
            offset2: [0; 3],
            group_ops: vec![],
            fcl_bytes: vec![],
        }
    }

    #[test]
    fn black_rectangle_is_aperture() {
        // type 3 (rectangle), colours [1,0] — the a8/o17 black-pane case.
        assert!(is_aperture(&obj(3, &[1, 0])));
        assert!(is_aperture(&obj(3, &[1, 1])));
        assert!(is_aperture(&obj(3, &[0, 0])));
    }

    #[test]
    fn masonry_is_not_aperture() {
        // type 1 (cube) with real colours — the a8/o11 trigger case.
        assert!(!is_aperture(&obj(1, &[10, 10, 6, 6, 15, 15])));
        // any face ≥ 2 disqualifies (partial masonry).
        assert!(!is_aperture(&obj(3, &[1, 5])));
        assert!(!is_aperture(&obj(3, &[2, 2])));
    }

    #[test]
    fn colourless_types_are_not_apertures() {
        assert!(!is_aperture(&obj(0, &[]))); // entrance
        assert!(!is_aperture(&obj(2, &[]))); // sensor
        assert!(!is_aperture(&obj(15, &[]))); // group
    }

    #[test]
    fn polygon_apertures() {
        // type 13 (pentagon) black — seen in the probe samples.
        assert!(is_aperture(&obj(13, &[1, 0])));
        assert!(is_aperture(&obj(11, &[1, 1])));
    }

    #[test]
    fn area_apertures_filters_and_collects_ids() {
        let objects = vec![
            obj(3, &[1, 0]), // aperture
            obj(1, &[10, 10, 6, 6, 15, 15]), // not
            obj(3, &[1, 1]), // aperture
        ];
        // ids are all 0 in these fixtures; assert by count + which indices pass
        let ap = area_apertures(&objects);
        assert_eq!(ap.len(), 2);
    }
}