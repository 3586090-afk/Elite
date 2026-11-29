//! T09-B — стыковка со станцией: проверки `ISDK` и исходы `MA62`.
//!
//! Источник правил — `docs/tasks/T09B_docking_research.md` §1–§3 (кассетная
//! ветка `main_flight_loop_part_9_of_16.asm`, гейт близости — `part_7`).
//! Числа asm берутся в байтовой sign-magnitude кодировке: знак — бит 7
//! старшего байта, величина — остальные биты, `1.0 = 96` в `hi`-байте.
//! Поэтому порог `214 = 0x80|86` означает «z носа отрицательный и
//! `|z_hi| >= 86`», а не знаковое сравнение.
//!
//! Только целочисленная арифметика (`i32`/`i64`/`u8`), без `float` и без
//! небезопасных конструкций; позиция станции — в fine units T07
//! (`1 unit = 256 fine`).

use crate::flight::Orientation;
use crate::ships::tdiv;

/// `nosev_z_hi >= 214` (§1 проверка 2): байт `0x80|86`, то есть нос станции
/// должен смотреть на корабль (`cos(t) >= 86/96`, t <= 26.3°).
pub const DOCK_NOSEV_Z_HI_MIN: u8 = 214;
/// `XX15+2 >= 89` (§1 проверка 4): конус подхода 22.0° (`arccos(89/96)`).
pub const DOCK_CONE_Z_HI_MIN: i32 = 89;
/// `|roofv_x_hi| >= 80` (§1 проверка 5): горизонтальность слота 33.6°.
pub const DOCK_ROOFV_X_HI_MIN: u8 = 80;
/// `DELTA < 5` в `MA62` ведёт в малый урон, иначе — смерть (§3).
pub const DOCK_MINOR_DELTA: u8 = 5;
/// Урон при `MA62` → `MA67` (`OOPS`): `damage = 5` (§3).
pub const DOCK_MINOR_DAMAGE: u8 = 5;
/// После малого урона `DELTA` принудительно становится `1` (§3).
pub const DOCK_DELTA_AFTER_HIT: u8 = 1;

/// Размер одной INWK-единицы в fine units (`hi`-байт, T07).
const HI_SCALE: i32 = 256;
/// Масштаб нормированного вектора `XX15`: `1.0 = 96`.
const UNIT_96: i64 = 96;
/// Бит знака в байтовой sign-magnitude кодировке.
const SIGN_BIT: u8 = 0x80;
/// Предел величины в байтовой sign-magnitude кодировке (`hi` = 127).
const MAG_LIMIT: u32 = 127;

/// Станция относительно корабля: вектор в fine units (1 unit = 256 fine).
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct StationApproach {
    pub position: [i32; 3],
    pub hostile: bool,
}

/// Какая проверка `ISDK` отказала в стыковке (по порядку §2).
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum DockRefusal {
    /// Гейт близости `part_7`: `hi == 0` и бит 7 lo сброшен.
    OutOfRange,
    /// Станция враждебна (`K%+NI%+32`, бит 7 AI-байта).
    Hostile,
    /// `nosev_z_hi` не прошёл порог `214`.
    NoseAngle,
    /// `XX15+2 < 0`: станция позади корабля.
    Heading,
    /// `XX15+2 < 89`: корабль вне конуса подхода.
    Cone,
    /// `|roofv_x_hi| < 80`: слот слишком завален по крену.
    SlotAngle,
}

/// Исход стыковки: успех, малый урон (`MA67`) или смерть (`DEATH`).
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum DockOutcome {
    /// Все проверки пройдены, `GOIN` → `BAY`.
    Docked,
    /// `DELTA < 5`: `damage = 5`, `DELTA` сбрасывается в `1`.
    MinorDamage { damage: u8, delta_after: u8 },
    /// `DELTA >= 5`: `JMP DEATH`.
    Death,
}

/// Отчёт `check_docking`: отказ (если был) и принятый исход.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct DockReport {
    pub refusal: Option<DockRefusal>,
    pub outcome: Option<DockOutcome>,
}

/// Старший байт в sign-magnitude кодировке: `1.0` (24576) → `96`,
/// `-1.0` → `0x80|96`; величина ограничена 127.
#[must_use]
pub fn signed_mag_hi(value: i32) -> u8 {
    let hi = tdiv(value, HI_SCALE);
    let magnitude = hi.unsigned_abs().min(MAG_LIMIT) as u8;
    if hi < 0 {
        SIGN_BIT | magnitude
    } else {
        magnitude
    }
}

/// Величина старшего байта без знака (`0..=127`).
#[must_use]
pub fn abs_hi(value: i32) -> u8 {
    tdiv(value, HI_SCALE).unsigned_abs().min(MAG_LIMIT) as u8
}

/// `XX15`: пропорционально масштабирует вектор так, чтобы `max(|v|)` стал `96`.
///
/// Считается в `i64` с усечением к нулю; нулевой вектор даёт `[0, 0, 0]`.
#[must_use]
pub fn unit_vector_96(v: [i32; 3]) -> [i32; 3] {
    let biggest = v
        .iter()
        .map(|component| i64::from(*component).abs())
        .max()
        .unwrap_or(0);
    if biggest == 0 {
        return [0, 0, 0];
    }
    v.map(|component| ((i64::from(component) * UNIT_96) / biggest) as i32)
}

/// Гейт близости из `part_7`: по каждой оси `|Δ| < 256` (hi == 0) и бит 7
/// младшего байта сброшен (`|Δ| < 128`).
#[must_use]
fn in_docking_range(position: [i32; 3]) -> bool {
    for axis in position.iter() {
        let magnitude = i64::from(*axis).abs();
        if magnitude >= i64::from(HI_SCALE) || magnitude & 0x80 != 0 {
            return false;
        }
    }
    true
}

/// Исход провала `ISDK` (`MA62`) по `DELTA`: `< 5` — малый урон, иначе смерть.
#[must_use]
fn failure_outcome(delta: u8) -> DockOutcome {
    if delta < DOCK_MINOR_DELTA {
        DockOutcome::MinorDamage {
            damage: DOCK_MINOR_DAMAGE,
            delta_after: DOCK_DELTA_AFTER_HIT,
        }
    } else {
        DockOutcome::Death
    }
}

/// Проверки стыковки в порядке §2: гейт → враждебность → нос → курс → конус →
/// слот → `Docked`.
///
/// Провал гейта — тихий `MA65`: `refusal = Some(OutOfRange)`, `outcome = None`,
/// урона нет. Провал проверок 2–6 — `MA62`: отказ фиксируется, а исход
/// выбирается по `delta` (малый урон или смерть).
#[must_use]
pub fn check_docking(
    station: &StationApproach,
    orientation: &Orientation,
    delta: u8,
) -> DockReport {
    if !in_docking_range(station.position) {
        return DockReport {
            refusal: Some(DockRefusal::OutOfRange),
            outcome: None,
        };
    }

    let refusal = if station.hostile {
        Some(DockRefusal::Hostile)
    } else if signed_mag_hi(orientation.nose[2]) < DOCK_NOSEV_Z_HI_MIN {
        Some(DockRefusal::NoseAngle)
    } else {
        let unit = unit_vector_96(station.position);
        if unit[2] < 0 {
            Some(DockRefusal::Heading)
        } else if unit[2] < DOCK_CONE_Z_HI_MIN {
            Some(DockRefusal::Cone)
        } else if abs_hi(orientation.roof[0]) < DOCK_ROOFV_X_HI_MIN {
            Some(DockRefusal::SlotAngle)
        } else {
            None
        }
    };

    match refusal {
        None => DockReport {
            refusal: None,
            outcome: Some(DockOutcome::Docked),
        },
        Some(reason) => DockReport {
            refusal: Some(reason),
            outcome: Some(failure_outcome(delta)),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Поза корабля только из носа и крыши: боковой вектор в проверках не
    /// участвует.
    fn pose(nose: [i32; 3], roof: [i32; 3]) -> Orientation {
        Orientation {
            nose,
            roof,
            side: [0, 0, 0],
        }
    }

    /// Корректная поза для успешной стыковки: нос на станцию, крыша вбок.
    fn docked_pose() -> Orientation {
        pose([0, 0, -24576], [24576, 0, 0])
    }

    fn station(position: [i32; 3], hostile: bool) -> StationApproach {
        StationApproach { position, hostile }
    }

    fn minor() -> DockOutcome {
        DockOutcome::MinorDamage {
            damage: DOCK_MINOR_DAMAGE,
            delta_after: DOCK_DELTA_AFTER_HIT,
        }
    }

    #[test]
    fn gate_rejects_far_or_high_low_bit() {
        // |z| = 200: hi == 0, но бит 7 lo установлен -> тихий MA65.
        let report = check_docking(&station([0, 0, 200], false), &docked_pose(), 8);
        assert_eq!(report.refusal, Some(DockRefusal::OutOfRange));
        assert_eq!(report.outcome, None);

        // |x| = 300: hi != 0.
        let report = check_docking(&station([300, 0, 0], false), &docked_pose(), 8);
        assert_eq!(report.refusal, Some(DockRefusal::OutOfRange));
        assert_eq!(report.outcome, None);

        // (0, 0, 100) гейт проходит.
        let report = check_docking(&station([0, 0, 100], false), &docked_pose(), 8);
        assert_eq!(report.refusal, None);
        assert_eq!(report.outcome, Some(DockOutcome::Docked));
    }

    #[test]
    fn nose_angle_threshold_and_delta_outcome() {
        assert_eq!(signed_mag_hi(-24576), 224);
        assert_eq!(signed_mag_hi(-(85 * 256)), 213);

        // 213 < 214: нос станции смотрит в сторону, DELTA 4 -> малый урон.
        let nose = [0, 0, -(85 * 256)];
        let mut report = check_docking(&station([0, 0, 100], false), &pose(nose, [24576, 0, 0]), 4);
        assert_eq!(report.refusal, Some(DockRefusal::NoseAngle));
        assert_eq!(report.outcome, Some(minor()));

        // DELTA 5 -> DEATH.
        report = check_docking(&station([0, 0, 100], false), &pose(nose, [24576, 0, 0]), 5);
        assert_eq!(report.refusal, Some(DockRefusal::NoseAngle));
        assert_eq!(report.outcome, Some(DockOutcome::Death));

        // Положительный нос (+96) порог 214 не проходит никогда.
        report = check_docking(
            &station([0, 0, 100], false),
            &pose([0, 0, 24576], [24576, 0, 0]),
            8,
        );
        assert_eq!(report.refusal, Some(DockRefusal::NoseAngle));
        assert_eq!(report.outcome, Some(DockOutcome::Death));
    }

    #[test]
    fn cone_boundary_and_heading() {
        // XX15+2 = 89 ровно на границе конуса -> Docked.
        let report = check_docking(&station([96, 0, 89], false), &docked_pose(), 8);
        assert_eq!(report.refusal, None);
        assert_eq!(report.outcome, Some(DockOutcome::Docked));

        // XX15+2 = 88 < 89 -> Cone, DELTA 5 -> Death.
        let report = check_docking(&station([96, 0, 88], false), &docked_pose(), 5);
        assert_eq!(report.refusal, Some(DockRefusal::Cone));
        assert_eq!(report.outcome, Some(DockOutcome::Death));

        // Станция за кормой: XX15+2 < 0 -> Heading.
        let report = check_docking(&station([0, 0, -100], false), &docked_pose(), 5);
        assert_eq!(report.refusal, Some(DockRefusal::Heading));
        assert_eq!(report.outcome, Some(DockOutcome::Death));
    }

    #[test]
    fn slot_angle_boundary() {
        // |roofv_x_hi| = 80 проходит.
        let report = check_docking(
            &station([0, 0, 100], false),
            &pose([0, 0, -24576], [-(80 * 256), 0, 0]),
            8,
        );
        assert_eq!(report.refusal, None);
        assert_eq!(report.outcome, Some(DockOutcome::Docked));

        // 79 < 80 -> SlotAngle, DELTA 4 -> малый урон.
        let report = check_docking(
            &station([0, 0, 100], false),
            &pose([0, 0, -24576], [-(79 * 256), 0, 0]),
            4,
        );
        assert_eq!(report.refusal, Some(DockRefusal::SlotAngle));
        assert_eq!(report.outcome, Some(minor()));
    }

    #[test]
    fn success_and_hostile_station() {
        let report = check_docking(&station([0, 0, 100], false), &docked_pose(), 8);
        assert_eq!(report.refusal, None);
        assert_eq!(report.outcome, Some(DockOutcome::Docked));

        // Враждебная станция: DELTA 4 -> урон, 8 -> смерть (проверки дальше не идут).
        let hostile = station([0, 0, 100], true);
        let report = check_docking(&hostile, &docked_pose(), 4);
        assert_eq!(report.refusal, Some(DockRefusal::Hostile));
        assert_eq!(report.outcome, Some(minor()));

        let report = check_docking(&hostile, &docked_pose(), 8);
        assert_eq!(report.refusal, Some(DockRefusal::Hostile));
        assert_eq!(report.outcome, Some(DockOutcome::Death));
    }

    #[test]
    fn helpers_cover_sign_magnitude_and_scaling() {
        assert_eq!(signed_mag_hi(24576), 96);
        assert_eq!(signed_mag_hi(0), 0);
        assert_eq!(signed_mag_hi(-1), 0);
        assert_eq!(abs_hi(-20480), 80);
        assert_eq!(abs_hi(-79 * 256), 79);

        // Нормировка XX15: max(|v|) -> 96, пропорционально, с усечением к нулю.
        assert_eq!(unit_vector_96([96, 0, 89]), [96, 0, 89]);
        assert_eq!(unit_vector_96([192, 0, 178]), [96, 0, 89]);
        assert_eq!(unit_vector_96([-96, 0, -48]), [-96, 0, -48]);
        assert_eq!(unit_vector_96([192, 0, 1]), [96, 0, 0]);
        assert_eq!(unit_vector_96([0, 0, 0]), [0, 0, 0]);
    }
}
