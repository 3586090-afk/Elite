//! T09-B: the `--dock` surface of `elite_app` must print the eleven docking
//! scenarios of [`elite_app::dock_demo`] in canonical form, followed by the
//! status anchor line.
//!
//! Only `std` is used: integer arithmetic only, no raw operations.

/// [T09-B] The demo prints one line per scenario plus the status anchor.
#[test]
fn dock_lines_has_eleven_scenarios_and_status() {
    let lines = elite_app::dock_demo::dock_lines();
    assert_eq!(
        lines.len(),
        12,
        "eleven scenario lines plus the status line"
    );
    assert_eq!(lines[0], "dock success: docked", "first scenario line");
    assert_eq!(
        lines[11], "STATUS: t09b-dock-ok",
        "status anchor must be last"
    );
}

/// [T09-B] The anchor outcomes of the table: a gate refusal, the nose threshold
/// with minor damage, the exact boundaries, and a heading death.
#[test]
fn dock_lines_anchor_outcomes() {
    let lines = elite_app::dock_demo::dock_lines();
    assert_eq!(
        lines[1], "dock gate_hi: refused(out_of_range)",
        "gate refusal"
    );
    assert_eq!(
        lines[4], "dock nose_85: minor-damage 5 (delta 1)",
        "nose 85 below the threshold with DELTA < 5"
    );
    assert_eq!(
        lines[8], "dock boundaries: docked",
        "exact thresholds still dock"
    );
    assert_eq!(
        lines[9], "dock heading: death (heading)",
        "station behind the ship"
    );
}

/// [T09-B] The eleven scenario lines start with `dock ` and their names (the
/// part before `:`) are unique.
#[test]
fn dock_lines_names_are_unique() {
    let lines = elite_app::dock_demo::dock_lines();
    let scenarios = &lines[..11];

    let mut names: Vec<&str> = Vec::with_capacity(scenarios.len());
    for line in scenarios {
        let rest = line
            .strip_prefix("dock ")
            .unwrap_or_else(|| panic!("scenario line must start with `dock `: {line}"));
        let (name, _) = rest
            .split_once(':')
            .unwrap_or_else(|| panic!("scenario line must contain `: `: {line}"));
        names.push(name);
    }
    assert_eq!(names.len(), 11, "eleven scenario names");

    let mut unique = names.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(
        unique.len(),
        names.len(),
        "scenario names must be unique: {names:?}"
    );
}
