//! Гиперпространственная навигация: расстояние между системами и дальность.
//!
//! Источник — `library/common/main/subroutine/tt111.asm:238-375` (`readdistnce`):
//!
//! ```text
//! x_delta = |QQ9 - QQ0|
//! y_delta = |QQ10 - QQ1| / 2          (галактика вдвое шире, чем выше)
//! (A P)   = SQUA2(x_delta)
//! (A P)   = SQUA2(y_delta), затем (R Q) = сумма обеих пар
//! Q       = LL5(R Q)                   (целая часть корня)
//! QQ8     = Q * 4
//! ```
//!
//! `QQ8` измеряется в десятых светового года: `7.0` св. лет — это `70`
//! (`variable/qq14.asm:1-6`, `tt23.asm:535-548`). Кассетный `hyp.asm` не
//! сравнивает `QQ8` с `70`: он отказывает при переполнении старшего байта
//! (`hyp.asm:404-409`, `QQ8 >= 256`) и при `QQ14 < QQ8` (`hyp.asm:424-433`),
//! поэтому практический предел прыжка задаёт топливо, максимум которого `70`
//! (`Commander::MAX_FUEL`). [`MAX_RANGE_UNITS`] — явный страж этого предела.
//! Старший байт суммы в кассетной версии складывается с переносом и
//! переполняется по модулю 256 (`tt111.asm:325-341`), поэтому здесь стоит
//! `wrapping_add` — это осознанный перенос 8-битной арифметики эталона.

use elite_core::math::{sqrt_ll5, squa2};
use elite_core::universe::Seeds;

/// Максимальная дальность прыжка в единицах `QQ8`: 7.0 световых лет.
pub const MAX_RANGE_UNITS: u16 = 70;

/// Расстояние между двумя точками галактики в единицах `QQ8`.
///
/// Координаты берутся прямо из сидов системы: `x = s1_hi`, `y = s0_hi`
/// (`tt111.asm:93-96`).
#[must_use]
pub fn distance_units(x0: u8, y0: u8, x1: u8, y1: u8) -> u16 {
    let dx = x0.abs_diff(x1);
    let dy = y0.abs_diff(y1) >> 1;

    let (x_high, x_low) = squa2(dx);
    let (y_high, y_low) = squa2(dy);

    // Младшие байты: CLC / ADC, старший байт получает перенос.
    let low_sum = u16::from(x_low) + u16::from(y_low);
    let low = low_sum as u8;
    let carry = (low_sum >> 8) as u8;
    let high = x_high.wrapping_add(y_high).wrapping_add(carry);

    u16::from(sqrt_ll5(high, low)) * 4
}

/// Галактические координаты системы с игровым номером `index`.
#[must_use]
pub fn system_position(index: u8) -> (u8, u8) {
    let seeds = Seeds::system_seeds(index);
    (seeds.galactic_x(), seeds.galactic_y())
}

/// Строка вида `3.6 ly` из расстояния в единицах `QQ8`.
#[must_use]
pub fn light_years_text(units: u16) -> String {
    format!("{}.{} ly", units / 10, units % 10)
}
