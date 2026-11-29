//! T09-B: детерминированный сценарий `--dock` (стыковка со станцией).
//!
//! Одиннадцать поз `Orientation` в fine units (`1.0 = 24576`) и векторов
//! станции `StationApproach` прогоняются через [`check_docking`] из
//! `elite_core::docking`; каждая строка печатается в каноническом виде, а
//! последняя — статус [`STATUS_LINE`].
//!
//! Сценарии покрывают порядок проверок `ISDK` §2: гейт близости, враждебность,
//! угол носа (порог `214`, обе стороны), курс, конус `89` и слот `80`, а также
//! развилку `MA62` по `DELTA < 5` (малый урон) и границы, которые проходят
//! ровно на пороге.
//!
//! Только целочисленная арифметика: значения `hi`-байта asm умножаются на
//! [`HI`] (`256` fine units) прямо в константах.

use elite_core::docking::{check_docking, DockOutcome, DockRefusal, DockReport, StationApproach};
use elite_core::flight::Orientation;

/// `1.0` компоненты направления в fine units (`96 * 256`).
const UNIT: i32 = 24576;
/// Одна единица `hi`-байта asm в fine units (`1 unit = 256 fine`).
const HI: i32 = 256;

/// Корректный нос: смотрит на станцию (`signed_mag_hi` = `0x80|96`).
const GOOD_NOSE: [i32; 3] = [0, 0, -UNIT];
/// Корректная крыша: горизонтальная (`abs_hi` = `96`).
const GOOD_ROOF: [i32; 3] = [UNIT, 0, 0];
/// Боковой вектор: в проверках `ISDK` не участвует, но триада полная.
const GOOD_SIDE: [i32; 3] = [-UNIT, 0, 0];

/// Последняя строка демо.
pub const STATUS_LINE: &str = "STATUS: t09b-dock-ok";

/// Одна поза сценария: станция, триада корабля и `DELTA`.
struct Scenario {
    /// Имя в первой строке вывода.
    name: &'static str,
    /// Позиция станции в fine units (гейт близости `part_7`).
    position: [i32; 3],
    /// Бит 7 AI-байта станции (`K%+NI%+32`).
    hostile: bool,
    /// Нос корабля в fine units.
    nose: [i32; 3],
    /// Крыша корабля в fine units.
    roof: [i32; 3],
    /// `DELTA` из `MA62`: `< 5` — малый урон, иначе смерть.
    delta: u8,
}

/// Сценарии в порядке вывода: успех, отказы, смерти и обе границы.
const SCENARIOS: [Scenario; 11] = [
    // 1: всё в порядке — гейт, нос, курс, конус и слот пройдены.
    Scenario {
        name: "success",
        position: [0, 0, 100],
        hostile: false,
        nose: GOOD_NOSE,
        roof: GOOD_ROOF,
        delta: 8,
    },
    // 2: `hi != 0` по x (`|x| = 300`) — тихий `MA65`.
    Scenario {
        name: "gate_hi",
        position: [300, 0, 0],
        hostile: false,
        nose: GOOD_NOSE,
        roof: GOOD_ROOF,
        delta: 8,
    },
    // 3: `hi == 0`, но бит 7 lo установлен (`|z| = 200`) — тоже `MA65`.
    Scenario {
        name: "gate_lo_bit",
        position: [0, 0, 200],
        hostile: false,
        nose: GOOD_NOSE,
        roof: GOOD_ROOF,
        delta: 8,
    },
    // 4: враждебная станция проверяется сразу после гейта.
    Scenario {
        name: "hostile",
        position: [0, 0, 100],
        hostile: true,
        nose: GOOD_NOSE,
        roof: GOOD_ROOF,
        delta: 8,
    },
    // 5: нос `-(85 * 256)` -> `hi = 0x80|85 = 213 < 214`; `DELTA 4` -> урон.
    Scenario {
        name: "nose_85",
        position: [0, 0, 100],
        hostile: false,
        nose: [0, 0, -(85 * HI)],
        roof: GOOD_ROOF,
        delta: 4,
    },
    // 6: та же поза с `DELTA 5` -> `DEATH`.
    Scenario {
        name: "nose_85_fast",
        position: [0, 0, 100],
        hostile: false,
        nose: [0, 0, -(85 * HI)],
        roof: GOOD_ROOF,
        delta: 5,
    },
    // 7: `XX15+2 = 88 < 89` — вне конуса подхода.
    Scenario {
        name: "cone_88",
        position: [96, 0, 88],
        hostile: false,
        nose: GOOD_NOSE,
        roof: GOOD_ROOF,
        delta: 5,
    },
    // 8: `|roofv_x_hi| = 79 < 80` — слот завален; `DELTA 4` -> урон.
    Scenario {
        name: "slot_79",
        position: [0, 0, 100],
        hostile: false,
        nose: GOOD_NOSE,
        roof: [-(79 * HI), 0, 0],
        delta: 4,
    },
    // 9: ровно на всех порогах (`214`, `89`, `80`) — стыковка проходит.
    Scenario {
        name: "boundaries",
        position: [96, 0, 89],
        hostile: false,
        nose: [0, 0, -(86 * HI)],
        roof: [-(80 * HI), 0, 0],
        delta: 8,
    },
    // 10: станция за кормой, `XX15+2 < 0` -> `Heading`.
    Scenario {
        name: "heading",
        position: [0, 0, -100],
        hostile: false,
        nose: GOOD_NOSE,
        roof: GOOD_ROOF,
        delta: 5,
    },
    // 11: положительный нос (`+96`) порог `214` не проходит никогда.
    Scenario {
        name: "nose_positive",
        position: [0, 0, 100],
        hostile: false,
        nose: [0, 0, UNIT],
        roof: GOOD_ROOF,
        delta: 8,
    },
];

/// Короткое snake_case-имя причины отказа (`DockRefusal`).
fn refusal_label(refusal: DockRefusal) -> &'static str {
    match refusal {
        DockRefusal::OutOfRange => "out_of_range",
        DockRefusal::Hostile => "hostile",
        DockRefusal::NoseAngle => "nose_angle",
        DockRefusal::Heading => "heading",
        DockRefusal::Cone => "cone",
        DockRefusal::SlotAngle => "slot_angle",
    }
}

/// Каноническая строка одного отчёта `check_docking`.
fn report_line(name: &str, report: DockReport) -> String {
    match report.outcome {
        None => {
            // Провал гейта: исход не выбран, причина — `OutOfRange`.
            let reason = report.refusal.map_or("unknown", refusal_label);
            format!("dock {name}: refused({reason})")
        }
        Some(DockOutcome::Docked) => format!("dock {name}: docked"),
        Some(DockOutcome::MinorDamage {
            damage,
            delta_after,
        }) => format!("dock {name}: minor-damage {damage} (delta {delta_after})"),
        Some(DockOutcome::Death) => {
            let reason = report.refusal.map_or("unknown", refusal_label);
            format!("dock {name}: death ({reason})")
        }
    }
}

/// Строка одного сценария: поза и станция сценария прогоняются через
/// [`check_docking`] и форматируются по исходу.
fn scenario_line(scenario: &Scenario) -> String {
    let orientation = Orientation {
        nose: scenario.nose,
        roof: scenario.roof,
        side: GOOD_SIDE,
    };
    let station = StationApproach {
        position: scenario.position,
        hostile: scenario.hostile,
    };
    let report = check_docking(&station, &orientation, scenario.delta);
    report_line(scenario.name, report)
}

/// Всё, что печатает `--dock`, по порядку: одиннадцать строк сценариев
/// [`SCENARIOS`], затем [`STATUS_LINE`].
#[must_use]
pub fn dock_lines() -> Vec<String> {
    let mut lines: Vec<String> = SCENARIOS.iter().map(scenario_line).collect();
    assert_eq!(
        lines.len(),
        SCENARIOS.len(),
        "every docking scenario must print exactly one line"
    );
    lines.push(STATUS_LINE.to_string());
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Полный ожидаемый вывод `--dock` по таблице T09-B.
    const EXPECTED: [&str; 12] = [
        "dock success: docked",
        "dock gate_hi: refused(out_of_range)",
        "dock gate_lo_bit: refused(out_of_range)",
        "dock hostile: death (hostile)",
        "dock nose_85: minor-damage 5 (delta 1)",
        "dock nose_85_fast: death (nose_angle)",
        "dock cone_88: death (cone)",
        "dock slot_79: minor-damage 5 (delta 1)",
        "dock boundaries: docked",
        "dock heading: death (heading)",
        "dock nose_positive: death (nose_angle)",
        STATUS_LINE,
    ];

    #[test]
    fn every_line_matches_the_t09b_table() {
        let lines = dock_lines();
        assert_eq!(lines.len(), EXPECTED.len());
        for (index, expected) in EXPECTED.iter().enumerate() {
            assert_eq!(lines[index], *expected, "line {index}");
        }
    }

    #[test]
    fn status_is_last_and_scenario_names_are_unique() {
        let lines = dock_lines();
        assert_eq!(lines.last().map(String::as_str), Some(STATUS_LINE));

        let mut names: Vec<&str> = SCENARIOS.iter().map(|scenario| scenario.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), SCENARIOS.len());
    }

    #[test]
    fn refusal_labels_are_snake_case() {
        let labels: Vec<&str> = [
            DockRefusal::OutOfRange,
            DockRefusal::Hostile,
            DockRefusal::NoseAngle,
            DockRefusal::Heading,
            DockRefusal::Cone,
            DockRefusal::SlotAngle,
        ]
        .iter()
        .map(|refusal| refusal_label(*refusal))
        .collect();
        assert_eq!(
            labels,
            vec![
                "out_of_range",
                "hostile",
                "nose_angle",
                "heading",
                "cone",
                "slot_angle",
            ]
        );
    }
}
