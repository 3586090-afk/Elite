//! T07 - flight: control angles, orientation rotation, normalisation,
//! speed and movement along the nose.
//!
//! Source of truth is section 2 of `docs/tasks/T07_flight.md`; the expected
//! numbers live in the fixture `tests/data/flight_expected.rs`, which is
//! generated independently by `docs/tasks/T07_gen_flight.py`.
//!
//! Units are the INWK fine units of a direction vector: `1.0 = 96 * 256 =
//! 24576` (the byte-scaled `nosev_hi` is 96). Every component is an `i32`
//! count of those units, and `hi(v) = tdiv(v, 256)` reuses
//! `elite_core::ships::tdiv`.

use crate::ships::{tdiv, Matrix3};

/// `1.0` of a direction component in fine units (`96 * 256`).
const UNIT: i32 = 24576;
/// Divisor of `hi(v)`: the byte-scaled component of a fine vector.
const HI_SCALE: i32 = 256;
/// Divisor turning fine units into the `256` scale of `Matrix3`.
const MATRIX_SCALE: i32 = 96;

/// Top speed of the flyable ship (blueprint byte #15).
pub const VIPER_MAX_SPEED: u8 = 32;
/// Key/joystick step of a roll command (`dokey.asm`).
pub const ROLL_STEP: i32 = 7;
/// Key/joystick step of a pitch command (`dokey.asm`).
pub const PITCH_STEP: i32 = 14;

/// Direction triad of the ship: nose, roof and side as three fine vectors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Orientation {
    pub nose: [i32; 3],
    pub roof: [i32; 3],
    pub side: [i32; 3],
}

/// Whole flying state: orientation, position in fine units and speed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FlightState {
    pub orientation: Orientation,
    pub position: [i32; 3],
    pub speed: u8,
}

/// Byte-scaled component of a fine vector (`hi` of INWK).
#[must_use]
fn hi(value: i32) -> i32 {
    tdiv(value, HI_SCALE)
}

/// Sign of an integer: `-1`, `0` or `+1`.
#[must_use]
fn sign(value: i32) -> i32 {
    if value > 0 {
        1
    } else if value < 0 {
        -1
    } else {
        0
    }
}

/// Squared fine length of a vector, in `i64` so the sum cannot overflow.
#[must_use]
fn squared_length(vector: [i32; 3]) -> i64 {
    let mut total: i64 = 0;
    for component in vector.iter() {
        let widened = *component as i64;
        total += widened * widened;
    }
    total
}

impl Orientation {
    /// Starting pose, facing the observer (scene `front` of T06, `YAW_180`).
    #[must_use]
    pub fn front() -> Orientation {
        Orientation {
            nose: [0, 0, -UNIT],
            roof: [0, UNIT, 0],
            side: [-UNIT, 0, 0],
        }
    }

    /// Projection matrix: rows are `[side, roof, nose]`, each element is the
    /// component rescaled from fine units to the `256` scale of `Matrix3`.
    /// For `front()` this is exactly `elite_core::ships::YAW_180`.
    #[must_use]
    pub fn matrix(&self) -> Matrix3 {
        let rows: [[i32; 3]; 3] = [self.side, self.roof, self.nose];
        let mut result: Matrix3 = [[0; 3]; 3];
        for (row_index, row) in rows.iter().enumerate() {
            for (column_index, value) in row.iter().enumerate() {
                result[row_index][column_index] = tdiv(*value, MATRIX_SCALE) as i16;
            }
        }
        result
    }

    /// Section 2.3 (`mvs4.asm`): the alpha pair first, then the beta pair,
    /// applied to each of the three vectors. Each `hi` reads the value that the
    /// previous line just wrote.
    pub fn pitch_roll(&mut self, alpha: i32, beta: i32) {
        self.nose = pitch_roll_vec(self.nose, alpha, beta);
        self.roof = pitch_roll_vec(self.roof, alpha, beta);
        self.side = pitch_roll_vec(self.side, alpha, beta);
    }

    /// Section 2.4 (`norm.asm`): rescale every vector back to length `1.0 =
    /// 24576`.
    pub fn normalise(&mut self) {
        self.nose = normalise_vec(self.nose);
        self.roof = normalise_vec(self.roof);
        self.side = normalise_vec(self.side);
    }
}

impl FlightState {
    /// Fresh state: front pose, position at the origin, speed `0`.
    #[must_use]
    pub fn new_front() -> FlightState {
        FlightState {
            orientation: Orientation::front(),
            position: [0, 0, 0],
            speed: 0,
        }
    }

    /// Section 2.5: speed plus the throttle step, clamped to `0..=VIPER_MAX_SPEED`.
    pub fn accelerate(&mut self, accel: i32) {
        let mut sum = self.speed as i32 + accel;
        sum = sum.clamp(0, VIPER_MAX_SPEED as i32);
        self.speed = sum as u8;
    }

    /// Section 2.6 (`mveit` part 3): move along the nose; the `FMLTU` shape
    /// truncates `abs(h) * speed * 4` by 256 downwards.
    pub fn advance(&mut self) {
        let nose = self.orientation.nose;
        let rate = self.speed as i32;
        for (axis, component) in nose.iter().enumerate() {
            let h = hi(*component);
            let step = (h.abs() * rate * 4) / HI_SCALE;
            self.position[axis] += sign(h) * step;
        }
    }

    /// One frame in the strict section 2.7 order: speed, angles, rotation,
    /// normalisation, movement.
    pub fn tick(&mut self, roll_rate: i32, pitch_rate: i32, accel: i32) {
        self.accelerate(accel);
        let (alpha, beta) = alpha_beta(roll_rate, pitch_rate);
        self.orientation.pitch_roll(alpha, beta);
        self.orientation.normalise();
        self.advance();
    }
}

/// Section 2.2 (`main_flight_loop_part_2_of_16.asm`): signed joystick rates into
/// the two rotation angles. `alpha` lands in `-31..=31`, `beta` in `-8..=8`.
#[must_use]
pub fn alpha_beta(roll_rate: i32, pitch_rate: i32) -> (i32, i32) {
    let roll_magnitude = roll_rate.abs();
    let roll_strength = if roll_magnitude < 32 {
        roll_magnitude / 8
    } else {
        roll_magnitude / 4
    };
    let alpha = -sign(roll_rate) * roll_strength;

    let pitch_steps = (pitch_rate.abs() + 4) / 16;
    let pitch_strength = if pitch_steps < 3 {
        pitch_steps / 2
    } else {
        pitch_steps
    };
    let beta = sign(pitch_rate) * pitch_strength;

    (alpha, beta)
}

/// Section 2.3 for one vector, in the exact line order of `mvs4.asm`.
#[must_use]
fn pitch_roll_vec(vector: [i32; 3], alpha: i32, beta: i32) -> [i32; 3] {
    let mut x = vector[0];
    let mut y = vector[1];
    let mut z = vector[2];

    y -= alpha * hi(x);
    x += alpha * hi(y);
    y -= beta * hi(z);
    z += beta * hi(y);

    [x, y, z]
}

/// Section 2.4 for one vector. A zero length is impossible while `1.0 = 24576`,
/// yet the vector is left untouched rather than dividing by zero.
#[must_use]
fn normalise_vec(vector: [i32; 3]) -> [i32; 3] {
    let length = isqrt(squared_length(vector));
    if length == 0 {
        return vector;
    }
    let scale = length as i32;
    vector.map(|component| tdiv(component * UNIT, scale))
}

/// Integer square root downwards (`value >= 0`), base-four digit by digit.
#[must_use]
pub fn isqrt(value: i64) -> i64 {
    if value < 2 {
        return if value < 0 { 0 } else { value };
    }

    let mut bit = 1i64;
    while bit <= value / 4 {
        bit *= 4;
    }

    let mut root = 0i64;
    let mut remainder = value;
    while bit != 0 {
        if remainder >= root + bit {
            remainder -= root + bit;
            root = (root >> 1) + bit;
        } else {
            root >>= 1;
        }
        bit >>= 2;
    }
    root
}
