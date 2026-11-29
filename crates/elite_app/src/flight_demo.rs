//! T07 §4: the deterministic `--flight` scenario of `elite_app`.
//!
//! The script is the eight-tick table of the independent T07 fixture
//! (`crates/elite_core/tests/data/flight_expected.rs`), so the printed lines can
//! be compared with that fixture by text: one line per tick, then the status
//! line.

use elite_core::flight::{alpha_beta, FlightState};

/// The eight scripted ticks: `(roll_rate, pitch_rate, accel)`.
pub const SCRIPT: [(i32, i32, i32); 8] = [
    (0, 0, 20),
    (0, 0, 20),
    (0, 0, 0),
    (0, 0, 0),
    (40, 0, 0),
    (0, 48, 0),
    (-40, 0, 0),
    (0, -48, 0),
];

/// Last line of the demo.
pub const STATUS_LINE: &str = "STATUS: t07-flight-ok";

/// Everything `--flight` prints, in order: one tick line per script entry,
/// then [`STATUS_LINE`].
#[must_use]
pub fn flight_lines() -> Vec<String> {
    let mut state = FlightState::new_front();
    let mut lines: Vec<String> = vec![];

    for (index, entry) in SCRIPT.iter().enumerate() {
        let (roll_rate, pitch_rate, accel) = *entry;
        state.tick(roll_rate, pitch_rate, accel);
        let (alpha, beta) = alpha_beta(roll_rate, pitch_rate);
        lines.push(format!(
            "tick {}: speed {}, x {}, y {}, z {}, alpha {}, beta {}",
            index,
            state.speed,
            state.position[0],
            state.position[1],
            state.position[2],
            alpha,
            beta,
        ));
    }

    lines.push(STATUS_LINE.to_string());
    lines
}
