//! Отчёт T01 о числовом ядре.
//!
//! Оставлен без изменений по смыслу: `docs/tasks/T01_VERIFY.ps1`,
//! `T02_VERIFY.ps1` и `T03_VERIFY.ps1` проверяют строки `Lave: system 7` и
//! `STATUS: core-online` у `cargo run -p elite_app` без аргументов. Для T04
//! добавлены режимы `--play` и `--demo`, а этот отчёт сохранён как режим по
//! умолчанию.

use elite_core::rng::{Rng, DEFAULT_SEED};
use elite_core::universe::{Seeds, LAVE_X, LAVE_Y};

/// Детерминированный текст отчёта T01, включая строку `STATUS: core-online`.
#[must_use]
pub fn core_report() -> String {
    let mut text = String::new();
    text.push_str("Elite numeric core / T01\n");
    text.push_str(&format!(
        "RAND seed = {:02X?} (EQUD &6C785349)\n",
        DEFAULT_SEED
    ));

    let lave = (0..=u8::MAX)
        .map(|number| (number, Seeds::system_seeds(number)))
        .find(|(_, seeds)| seeds.galactic_x() == LAVE_X && seeds.galactic_y() == LAVE_Y);

    if let Some((number, seeds)) = lave {
        let data = seeds.system_data();
        let whole = data.population / 10;
        let fraction = data.population % 10;
        text.push_str(&format!("Lave: system {number} (galaxy 0)\n"));
        text.push_str(&format!(
            "  seeds: {:04X} {:04X} {:04X}\n",
            seeds.s0, seeds.s1, seeds.s2
        ));
        text.push_str(&format!(
            "  coordinates: ({}, {})\n",
            seeds.galactic_x(),
            seeds.galactic_y()
        ));
        text.push_str(&format!("  economy: {}\n", data.economy));
        text.push_str(&format!("  government: {}\n", data.government));
        text.push_str(&format!("  tech level: {}\n", data.tech_level + 1));
        text.push_str(&format!(
            "  population: {} = {whole}.{fraction} billion\n",
            data.population
        ));
        text.push_str(&format!("  productivity: {}\n", data.productivity));
    } else {
        text.push_str("Lave not found in galaxy 0\n");
    }

    let mut rng = Rng::with_default_seed();
    text.push_str("DORND from DEFAULT_SEED:");
    for _ in 0..8 {
        text.push_str(&format!(" {}", rng.dornd().a));
    }
    text.push_str("\nSTATUS: core-online\n");
    text
}
