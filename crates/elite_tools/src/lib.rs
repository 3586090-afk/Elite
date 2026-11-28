//! Формат текстового дампа галактики 0.
//!
//! Логика вынесена в библиотеку специально и для `elite_tools -- dump-galaxy0`, и для
//! теста `tests/dump_galaxy0.rs`: утилита и проверка печатают одни и те же
//! строки, а не две копии формата.

use elite_core::universe::Seeds;

/// Одна строка дампа: `index x y economy government tech population productivity`.
///
/// `index` — игровой номер системы 0..255: `Seeds::system_seeds(index)` это
/// `4 * index` твистов сидов (`tt20.asm:17-28`).
#[must_use]
pub fn dump_line(index: u8) -> String {
    let seeds = Seeds::system_seeds(index);
    let data = seeds.system_data();
    format!(
        "{index} {} {} {} {} {} {} {}",
        seeds.galactic_x(),
        seeds.galactic_y(),
        data.economy,
        data.government,
        data.tech_level,
        data.population,
        data.productivity
    )
}

/// Все 256 строк дампа галактики 0, по номерам систем 0..=255.
#[must_use]
pub fn dump_galaxy0() -> Vec<String> {
    (0..=255u8).map(dump_line).collect()
}
