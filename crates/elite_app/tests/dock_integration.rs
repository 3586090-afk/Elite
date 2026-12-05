//! T09-C: integration surface of the three docking scenarios.
//!
//! [`elite_app::dock_test`] drives the public game API
//! ([`Game::set_station_approach`] + [`Game::try_dock`]), and the `--dock-test`
//! mode of the `elite_app` binary prints that output with the status anchor.
//!
//! Only `std` is used: integer arithmetic only, no raw operations.

use elite_app::dock_test::{
    dock_test_aimed_lines, dock_test_hostile_lines, dock_test_no_station_lines, STATUS_LINE,
};
use elite_app::{DockError, Game};
use elite_core::docking::{check_docking, DockOutcome, DockRefusal};
use elite_core::flight::Orientation;

/// `1.0` component of a direction vector in fine units (`96 * 256`).
const UNIT: i32 = 24576;

/// A station one `hi` byte in front of the ship: inside the `part_7` gate, so
/// every ISDK check after the gate can run.
fn station_ahead(hostile: bool) -> elite_core::docking::StationApproach {
    elite_core::docking::StationApproach {
        position: [0, 0, 100],
        hostile,
    }
}

/// A pose that passes every ISDK check: nose on the station, roof level, full
/// side vector.
fn pose_ok() -> Orientation {
    Orientation {
        nose: [0, 0, -UNIT],
        roof: [UNIT, 0, 0],
        side: [-UNIT, 0, 0],
    }
}

/// A pose whose nose fails the `214` threshold; used with a small `DELTA`.
fn pose_bad_nose() -> Orientation {
    Orientation {
        nose: [0, 0, -21760],
        roof: [UNIT, 0, 0],
        side: [-UNIT, 0, 0],
    }
}

/// [T09-C] A valid approach docks and the `DOCKED` flag is set.
#[test]
fn aimed_scenario_docks_and_sets_flag() {
    let mut game = Game::new();
    game.set_station_approach(Some(station_ahead(false)));

    match game.try_dock(&pose_ok(), 8) {
        Ok(DockOutcome::Docked) => assert!(game.docked(), "DOCKED flag must be set"),
        other => panic!("valid approach must dock, got {other:?}"),
    }

    let lines = dock_test_aimed_lines();
    assert!(!lines.is_empty(), "the scenario prints at least one line");
    assert_eq!(
        lines[0],
        "aimed: station at (0, 0, 100) fine units, hostile = false"
    );
    let last = lines.last().expect("scenario always has a final line");
    assert!(last.contains("outcome docked"), "{last}");
    assert!(last.contains("DOCKED flag = true"), "{last}");
}

/// [T09-C] Without station data the attempt fails and nothing is docked.
#[test]
fn no_station_scenario_is_refused() {
    let mut game = Game::new();
    game.set_station_approach(None);

    let error = match game.try_dock(&pose_ok(), 8) {
        Ok(outcome) => panic!("docking without a station must fail, got {outcome:?}"),
        Err(error) => error,
    };
    assert_eq!(error, DockError::NoStation, "the gate maps to NoStation");
    assert!(!game.docked(), "DOCKED flag stays false");

    let lines = dock_test_no_station_lines();
    assert!(
        lines.len() >= 3,
        "the scenario reports the attempt and its result: {lines:?}"
    );
    let last = lines.last().expect("scenario always has a final line");
    assert!(last.contains("DOCKED flag = false"), "{last}");
    assert!(
        lines.iter().all(|line| line.starts_with("no-station:")),
        "every line belongs to the no-station scenario: {lines:?}"
    );
}

/// [T09-C] A hostile station is refused by ISDK and `MA62` gives death.
#[test]
fn hostile_scenario_reports_refusal() {
    let approach = station_ahead(true);
    let report = check_docking(&approach, &pose_ok(), 8);

    assert_eq!(
        report.refusal,
        Some(DockRefusal::Hostile),
        "bit 7 of the AI byte must refuse before any other check"
    );
    assert_eq!(
        report.outcome,
        Some(DockOutcome::Death),
        "MA62 with DELTA >= 5 kills the ship"
    );

    let lines = dock_test_hostile_lines();
    assert!(
        lines
            .iter()
            .any(|line| line
                == "hostile: ISDK check refuses with reason hostile (bit 7 of the AI byte)"),
        "the refusal reason must be printed: {lines:?}"
    );
    let last = lines.last().expect("scenario always has a final line");
    assert!(
        last.starts_with("hostile: Game::try_dock"),
        "the scenario ends with the actual game result: {last}"
    );
    assert!(last.contains("outcome death"), "{last}");
    assert!(last.contains("DOCKED flag = false"), "{last}");
    assert!(
        lines.iter().all(|line| line.starts_with("hostile:")),
        "every line belongs to the hostile scenario: {lines:?}"
    );
}

/// [T09-C] `Game::try_dock` reports minor damage when `DELTA < 5`, and does not
/// set `DOCKED`.
#[test]
fn small_delta_gives_minor_damage() {
    let mut game = Game::new();
    game.set_station_approach(Some(station_ahead(false)));

    match game.try_dock(&pose_bad_nose(), 2) {
        Ok(DockOutcome::MinorDamage {
            damage,
            delta_after,
        }) => {
            assert_eq!(damage, elite_core::docking::DOCK_MINOR_DAMAGE);
            assert_eq!(delta_after, elite_core::docking::DOCK_DELTA_AFTER_HIT);
            assert!(!game.docked(), "minor damage leaves the ship undocked");
        }
        other => panic!("nose 85 with DELTA 2 must give minor damage, got {other:?}"),
    }
}

/// [T09-C] Scenario output is fully deterministic (no RNG, no clock).
#[test]
fn scenarios_are_deterministic() {
    let aimed = dock_test_aimed_lines();
    assert_eq!(aimed, dock_test_aimed_lines(), "aimed must repeat");

    let no_station = dock_test_no_station_lines();
    assert_eq!(
        no_station,
        dock_test_no_station_lines(),
        "no-station must repeat"
    );

    let hostile = dock_test_hostile_lines();
    assert_eq!(hostile, dock_test_hostile_lines(), "hostile must repeat");

    let mut all = aimed;
    all.extend(no_station);
    all.extend(hostile);
    assert!(
        !all.iter().any(|line| line == STATUS_LINE),
        "the status anchor belongs to the CLI runner, not a scenario"
    );
}

/// [T09-C] Every line is tagged by its scenario, and the three scenarios are
/// exactly `aimed`, `no-station` and `hostile`.
#[test]
fn scenario_names_are_unique() {
    let mut lines = dock_test_aimed_lines();
    lines.extend(dock_test_no_station_lines());
    lines.extend(dock_test_hostile_lines());

    let names: Vec<&str> = lines
        .iter()
        .map(|line| {
            line.split_once(':')
                .expect("every line is `name: detail`")
                .0
        })
        .collect();

    let mut unique: Vec<&str> = names.clone();
    unique.sort_unstable();
    unique.dedup();

    assert_eq!(
        unique,
        ["aimed", "hostile", "no-station"],
        "exactly three scenarios must be tagged"
    );
    for (line, name) in lines.iter().zip(names.iter()) {
        assert!(line.starts_with(name), "{line} must start with its own tag");
    }
}

/// [T09-C] `elite_app --dock-test` prints the three scenarios and ends with the
/// status anchor.
#[test]
fn cli_prints_dock_test_scenarios() {
    let binary = env!("CARGO_BIN_EXE_elite_app");
    let output = std::process::Command::new(binary)
        .arg("--dock-test")
        .output()
        .expect("the elite_app binary must be runnable in this test");

    assert!(
        output.status.success(),
        "--dock-test must exit successfully: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).expect("--dock-test prints UTF-8 text");
    let printed: Vec<&str> = stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();

    for scenario in ["aimed:", "no-station:", "hostile:"] {
        assert!(
            stdout.contains(scenario),
            "--dock-test must include scenario `{scenario}`"
        );
    }
    assert_eq!(
        printed.last().map(|line| line.to_string()),
        Some(STATUS_LINE.to_string()),
        "the status anchor must be the last line"
    );
}
