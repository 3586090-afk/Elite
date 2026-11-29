//! T09-B docking checks (`ISDK`) and outcomes (`MA62`) pinned to asm numbers.
//!
//! Expected values come from `docs/tasks/T09B_docking_research.md` §1, §3 and
//! the §5 test table, never from the implementation: `nosev_z_hi >= 214`
//! (`0x80|86`), `XX15+2 >= 89` (approach cone), `|roofv_x_hi| >= 80` (slot),
//! `DELTA < 5` -> `damage = 5`, `DELTA -> 1`, otherwise `DEATH`. The byte
//! thresholds are sign-magnitude (`1.0 = 96` in the `hi` byte, `1.0 = 24576`
//! in fine units), so 214 is "nose z negative with `|z_hi| >= 86`", not a
//! signed comparison.

use elite_core::docking::{
    abs_hi, check_docking, signed_mag_hi, unit_vector_96, DockOutcome, DockRefusal, DockReport,
    StationApproach, DOCK_CONE_Z_HI_MIN, DOCK_MINOR_DAMAGE, DOCK_MINOR_DELTA, DOCK_NOSEV_Z_HI_MIN,
    DOCK_ROOFV_X_HI_MIN,
};
use elite_core::flight::Orientation;

/// Fine units of `1.0` of a direction vector (`96 * 256`).
const UNIT: i32 = 24576;

/// "Good" ship: the station is dead ahead (nose `z = -96`), the roof points
/// at `x = +96`, the side is the mirrored `x` vector. Built literally so that
/// every test controls all three axes.
fn good_pose() -> Orientation {
    Orientation {
        nose: [0, 0, -UNIT],
        roof: [UNIT, 0, 0],
        side: [-UNIT, 0, 0],
    }
}

/// The good side vector, kept for poses that override nose and/or roof.
fn good_side() -> [i32; 3] {
    [-UNIT, 0, 0]
}

/// A pose with the given nose and roof vectors, good side.
fn pose(nose: [i32; 3], roof: [i32; 3]) -> Orientation {
    Orientation {
        nose,
        roof,
        side: good_side(),
    }
}

fn station(position: [i32; 3], hostile: bool) -> StationApproach {
    StationApproach { position, hostile }
}

fn minor_damage() -> DockOutcome {
    DockOutcome::MinorDamage {
        damage: DOCK_MINOR_DAMAGE,
        delta_after: 1,
    }
}

fn check(position: [i32; 3], hostile: bool, orientation: &Orientation, delta: u8) -> DockReport {
    check_docking(&station(position, hostile), orientation, delta)
}

// [1] §5 row 1: inside the gate and all angles good -> GOIN -> Docked.
#[test]
fn success_docks_with_good_pose() {
    let report = check([0, 0, 100], false, &good_pose(), 8);
    assert_eq!(report.refusal, None);
    assert_eq!(report.outcome, Some(DockOutcome::Docked));
}

// [2] §5 row 3: hi byte of x is 1 (300 / 256 != 0) -> silent MA65, no damage.
#[test]
fn gate_rejects_out_of_range_hi() {
    let report = check([300, 0, 0], false, &good_pose(), 8);
    assert_eq!(report.refusal, Some(DockRefusal::OutOfRange));
    assert_eq!(report.outcome, None);
}

// [3] §5 row 2: hi byte of z is 0 but bit 7 of the lo byte is set
// (|Δ| = 200 >= 128) -> silent MA65, no damage.
#[test]
fn gate_rejects_high_low_bit() {
    // hi(200) == 0, yet 200 & 0x80 != 0.
    let report = check([0, 0, 200], false, &good_pose(), 8);
    assert_eq!(report.refusal, Some(DockRefusal::OutOfRange));
    assert_eq!(report.outcome, None);
}

// [4] §5 row 4: hostile station (AI byte bit 7) -> Hostile, DELTA 8 -> DEATH.
#[test]
fn hostile_station_is_death() {
    let report = check([0, 0, 100], true, &good_pose(), 8);
    assert_eq!(report.refusal, Some(DockRefusal::Hostile));
    assert_eq!(report.outcome, Some(DockOutcome::Death));
}

// [5] §5 row 5: nosev_z_hi = 0x80|85 = 213 < 214 -> NoseAngle, DELTA 4 < 5
// -> damage 5, DELTA -> 1 (MA67).
#[test]
fn nose_85_degrees_takes_minor_damage() {
    let nose = [0, 0, -(85 * 256)];
    assert_eq!(signed_mag_hi(nose[2]), 213);
    let report = check([0, 0, 100], false, &pose(nose, [UNIT, 0, 0]), 4);
    assert_eq!(report.refusal, Some(DockRefusal::NoseAngle));
    assert_eq!(report.outcome, Some(minor_damage()));
}

// [6] Same 85-degree nose, DELTA 5 -> the MA62 threshold is `DELTA >= 5`
// -> DEATH.
#[test]
fn nose_85_degrees_at_delta_5_is_death() {
    let nose = [0, 0, -(85 * 256)];
    let report = check([0, 0, 100], false, &pose(nose, [UNIT, 0, 0]), 5);
    assert_eq!(report.refusal, Some(DockRefusal::NoseAngle));
    assert_eq!(report.outcome, Some(DockOutcome::Death));
}

// [7] §5 row 6: XX15+2 = 88 < 89, i.e. outside the 22.0-degree approach cone
// -> Cone, DELTA 5 -> DEATH.
#[test]
fn approach_cone_88_is_death() {
    assert_eq!(unit_vector_96([96, 0, 88]), [96, 0, 88]);
    let report = check([96, 0, 88], false, &good_pose(), 5);
    assert_eq!(report.refusal, Some(DockRefusal::Cone));
    assert_eq!(report.outcome, Some(DockOutcome::Death));
}

// [8] §5 row 7: |roofv_x_hi| = 79 < 80 (roll too steep for the slot)
// -> SlotAngle, DELTA 4 -> damage 5, DELTA -> 1.
#[test]
fn slot_angle_79_takes_minor_damage() {
    let roof = [-(79 * 256), 0, 0];
    assert_eq!(abs_hi(roof[0]), 79);
    let report = check([0, 0, 100], false, &pose([0, 0, -UNIT], roof), 4);
    assert_eq!(report.refusal, Some(DockRefusal::SlotAngle));
    assert_eq!(report.outcome, Some(minor_damage()));
}

// [9] §5 row 8: every threshold met exactly — XX15+2 = 89, nosev_z_hi =
// 0x80|86 = 214, |roofv_x_hi| = 80 -> Docked.
#[test]
fn exact_boundaries_still_dock() {
    let nose = [0, 0, -(86 * 256)];
    let roof = [-(80 * 256), 0, 0];
    assert_eq!(signed_mag_hi(nose[2]), DOCK_NOSEV_Z_HI_MIN);
    assert_eq!(abs_hi(roof[0]), DOCK_ROOFV_X_HI_MIN);
    assert_eq!(unit_vector_96([96, 0, 89])[2], DOCK_CONE_Z_HI_MIN);
    let report = check([96, 0, 89], false, &pose(nose, roof), 8);
    assert_eq!(report.refusal, None);
    assert_eq!(report.outcome, Some(DockOutcome::Docked));
}

// [10] §5 row 9: XX15+2 = -96 < 0, the station is behind us -> Heading
// (check 3) fires before the cone check, DELTA 5 -> DEATH.
#[test]
fn heading_behind_station_is_death() {
    assert_eq!(unit_vector_96([0, 0, -100]), [0, 0, -96]);
    let report = check([0, 0, -100], false, &good_pose(), 5);
    assert_eq!(report.refusal, Some(DockRefusal::Heading));
    assert_eq!(report.outcome, Some(DockOutcome::Death));
}

// [11] §5 row 10: nosev_z_hi = +96 (nose points away from the station), the
// sign-magnitude byte never reaches 214 -> NoseAngle, DELTA 8 -> DEATH.
#[test]
fn positive_nose_is_nose_angle_death() {
    let nose = [0, 0, UNIT];
    assert_eq!(signed_mag_hi(nose[2]), 96);
    let report = check([0, 0, 100], false, &pose(nose, [UNIT, 0, 0]), 8);
    assert_eq!(report.refusal, Some(DockRefusal::NoseAngle));
    assert_eq!(report.outcome, Some(DockOutcome::Death));
}

// [12] Sign-magnitude helpers: sign bit is 0x80, magnitude is the fine value
// / 256, so `-1.0` -> 0x80|96 = 224 and `+1.0` -> 96.
#[test]
fn signed_mag_hi_encodes_sign_in_bit_7() {
    assert_eq!(signed_mag_hi(-24576), 224);
    assert_eq!(signed_mag_hi(24576), 96);
    assert_eq!(signed_mag_hi(-(80 * 256)), 0x80 | 80);
}

// [13] `abs_hi` keeps only the magnitude, so it sees a mirrored roof vector
// as 80 (the slot check uses |roofv_x_hi|).
#[test]
fn abs_hi_drops_the_sign_bit() {
    assert_eq!(abs_hi(-(80 * 256)), 80);
    assert_eq!(abs_hi(24576), 96);
    assert_eq!(abs_hi(0), 0);
}

// [14] XX15 is the normalised station->ship vector: max component becomes 96
// and the others scale proportionally with truncation.
#[test]
fn unit_vector_96_normalises_to_96() {
    assert_eq!(unit_vector_96([0, 0, 100]), [0, 0, 96]);
    assert_eq!(unit_vector_96([96, 0, 89]), [96, 0, 89]);
    assert_eq!(unit_vector_96([0, 0, -50]), [0, 0, -96]);
}

// [15] Gate boundaries per axis: |Δ| = 127 keeps hi == 0 and clears bit 7 of
// the lo byte, so the gate opens (the later checks may still refuse);
// |Δ| = 128 sets bit 7 of lo and |Δ| = 256 sets hi -> OutOfRange, no damage.
#[test]
fn gate_axis_boundaries() {
    let inside = check([127, 0, 100], false, &good_pose(), 8);
    assert_ne!(inside.refusal, Some(DockRefusal::OutOfRange));
    assert!(inside.outcome.is_some(), "gate passed => an outcome exists");

    for position in [[128, 0, 100], [0, 0, 256], [0, -256, 0]] {
        let report = check(position, false, &good_pose(), 8);
        assert_eq!(report.refusal, Some(DockRefusal::OutOfRange));
        assert_eq!(report.outcome, None);
    }
}

// [16] Check order of §2: hostility is tested before the nose angle, so a
// hostile station with a bad nose reports Hostile, never NoseAngle.
#[test]
fn hostile_check_precedes_nose_check() {
    let bad_nose = pose([0, 0, -(85 * 256)], [UNIT, 0, 0]);
    let report = check([0, 0, 100], true, &bad_nose, 8);
    assert_eq!(report.refusal, Some(DockRefusal::Hostile));
    assert_eq!(report.outcome, Some(DockOutcome::Death));
}

// [17] The MA62 branch point is exactly DELTA 5: 4 -> MinorDamage, 5 -> Death
// for the same refusal, and the constants behind it come from asm.
#[test]
fn minor_damage_threshold_is_delta_5() {
    assert_eq!(DOCK_MINOR_DELTA, 5);
    assert_eq!(DOCK_MINOR_DAMAGE, 5);
    let pos = [0, 0, 100];
    let bad_nose = pose([0, 0, -(85 * 256)], [UNIT, 0, 0]);
    assert_eq!(
        check(pos, false, &bad_nose, 4),
        DockReport {
            refusal: Some(DockRefusal::NoseAngle),
            outcome: Some(minor_damage()),
        }
    );
    assert_eq!(
        check(pos, false, &bad_nose, 5),
        DockReport {
            refusal: Some(DockRefusal::NoseAngle),
            outcome: Some(DockOutcome::Death),
        }
    );
}
