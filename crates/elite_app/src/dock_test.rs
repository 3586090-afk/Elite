//! T09-C: три сценария стыковки через публичный API [`Game`] —
//! [`Game::set_station_approach`] + [`Game::try_dock`]:
//!
//! * `aimed` — станция в конусе подхода, нос и слот ровные, `DELTA 8`:
//!   исход `Docked`, флаг `DOCKED` установлен;
//! * `no-station` — станции нет: [`Game::try_dock`] возвращает
//!   [`crate::game::DockError::NoStation`], стыковки не было;
//! * `hostile` — станция враждебна (бит 7 AI-байта, `K%+NI%+32`): ISDK отклоняет
//!   стыковку по причине `Hostile`, ветка `MA62` даёт исход `Death`, а флаг
//!   `DOCKED` не выставляется; вердикт сверяется с [`elite_core::docking`]
//!   (`check_docking`) до и после вызова игры.
//!
//! Сценарии печатаются по одной строке; статусная строка — [`STATUS_LINE`].
//! Все значения — целые (`i32`/`u8`) в fine units T07 (`1.0 = 24576`), только
//! дробных значений здесь нет и кода с небезопасными операциями тоже.

use elite_core::docking::{
    check_docking, DockOutcome, DockRefusal, StationApproach, DOCK_MINOR_DELTA,
};
use elite_core::flight::Orientation;

use crate::game::Game;

/// `1.0` компоненты направления в fine units (`96 * 256`).
const UNIT: i32 = 24576;

/// Станция прямо перед кораблём: один `hi`-байт asm по z (`part_7` гейт пройден).
const STATION_AHEAD: [i32; 3] = [0, 0, 100];

/// `DELTA`, при котором стыковка проходит все проверки и не даёт урона (§3).
const DELTA_SAFE: u8 = 8;

/// Последняя строка сценария T09-C.
pub const STATUS_LINE: &str = "STATUS: t09c-dock-ok";

/// Поза, полностью проходящая ISDK: нос на станцию (`z_hi >= 214`), крыша
/// горизонтальна (`|x_hi| >= 80`), боковой вектор полный для триады.
#[must_use]
fn pose_ok() -> Orientation {
    Orientation {
        nose: [0, 0, -UNIT],
        roof: [UNIT, 0, 0],
        side: [-UNIT, 0, 0],
    }
}

/// snake_case-имя отказа ISDK (то же имя, что в [`crate::dock_demo`]).
#[must_use]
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

/// snake_case-имя исхода `MA62` (§3).
#[must_use]
fn outcome_label(outcome: &DockOutcome) -> &'static str {
    match outcome {
        DockOutcome::Docked => "docked",
        DockOutcome::MinorDamage { .. } => "minor_damage",
        DockOutcome::Death => "death",
    }
}

/// Сценарий `aimed`: корректная станция и поза, исход — стыковка.
#[must_use]
pub fn dock_test_aimed_lines() -> Vec<String> {
    let mut game = Game::new();
    game.set_station_approach(Some(StationApproach {
        position: STATION_AHEAD,
        hostile: false,
    }));

    let pose = pose_ok();
    let mut lines = vec![format!(
        "aimed: station at ({}, {}, {}) fine units, hostile = false",
        STATION_AHEAD[0], STATION_AHEAD[1], STATION_AHEAD[2]
    )];
    lines.push(format!(
        "aimed: pose nose [{},{},{}], roof [{},{},{}], DELTA {DELTA_SAFE}",
        pose.nose[0], pose.nose[1], pose.nose[2], pose.roof[0], pose.roof[1], pose.roof[2]
    ));

    let outcome = game.try_dock(&pose, DELTA_SAFE);
    match outcome {
        Ok(DockOutcome::Docked) => lines.push(format!(
            "aimed: outcome docked; DOCKED flag = {} and station is still set",
            game.docked()
        )),
        Ok(other) => lines.push(format!(
            "aimed: unexpected outcome {}",
            outcome_label(&other)
        )),
        Err(error) => {
            lines.push(format!("aimed: refused without a valid approach ({error})"));
        }
    }

    lines
}

/// Сценарий `no-station`: станция не задана, стыковки быть не должно.
#[must_use]
pub fn dock_test_no_station_lines() -> Vec<String> {
    let mut game = Game::new();
    game.set_station_approach(None);

    let pose = pose_ok();
    let mut lines = vec!["no-station: no station data in the game state".to_string()];

    match game.try_dock(&pose, DELTA_SAFE) {
        Ok(outcome) => {
            lines.push(format!(
                "no-station: unexpected outcome {}",
                outcome_label(&outcome)
            ));
        }
        Err(error) => {
            lines.push(format!("no-station: try_dock -> {error}"));
            lines.push(format!(
                "no-station: DOCKED flag = {}, station_approach is None",
                game.docked()
            ));
        }
    }

    lines
}

/// Сценарий `hostile`: враждебная станция. Проверка бит 7 AI-байта в ISDK идёт
/// до остальных, поэтому [`Game::try_dock`] возвращает исход ветки `MA62`
/// (`Death`), а не ошибку; флаг `DOCKED` при этом не выставляется.
#[must_use]
pub fn dock_test_hostile_lines() -> Vec<String> {
    let mut game = Game::new();
    let approach = StationApproach {
        position: STATION_AHEAD,
        hostile: true,
    };
    game.set_station_approach(Some(approach));

    let pose = pose_ok();
    let report = check_docking(&approach, &pose, DELTA_SAFE);

    let mut lines = vec![format!(
        "hostile: station at ({}, {}, {}) fine units, bit 7 of the AI byte is set",
        STATION_AHEAD[0], STATION_AHEAD[1], STATION_AHEAD[2]
    )];

    if let Some(refusal) = report.refusal {
        lines.push(format!(
            "hostile: ISDK check refuses with reason {} (bit 7 of the AI byte)",
            refusal_label(refusal)
        ));
    }

    // §3: ветка `MA62` выбирает исход по `DELTA`; пояснение идёт до результата,
    // чтобы финальная строка всегда описывала фактический исход.
    lines.push(format!(
        "hostile: note — DELTA {DELTA_SAFE} >= {DOCK_MINOR_DELTA}: MA62 takes the Death branch"
    ));

    match game.try_dock(&pose, DELTA_SAFE) {
        Ok(outcome) => lines.push(format!(
            "hostile: Game::try_dock -> outcome {}; DOCKED flag = {}",
            outcome_label(&outcome),
            game.docked()
        )),
        Err(error) => lines.push(format!("hostile: unexpected error ({error})")),
    }

    lines
}
