//! Консольный отчёт числового ядра Elite (этап T01: без окна, звука и ввода).
//!
//! Печатает найденный перебором номер системы Lave, её данные, первые 8 чисел
//! DORND из эталонного сида и строку статуса ядра.

use elite_core::rng::{Rng, DEFAULT_SEED};
use elite_core::universe::{Seeds, LAVE_X, LAVE_Y};

fn main() {
    println!("Elite numeric core / T01");
    println!("RAND seed = {:02X?} (EQUD &6C785349)", DEFAULT_SEED);

    // Перебор 256 систем галактики 0 по координатам Lave.
    let lave = (0..=255u8)
        .map(|number| (number, Seeds::system_seeds(number)))
        .find(|(_, seeds)| seeds.galactic_x() == LAVE_X && seeds.galactic_y() == LAVE_Y);

    if let Some((number, seeds)) = lave {
        let data = seeds.system_data();
        let whole = data.population / 10;
        let fraction = data.population % 10;
        println!("Lave: system {number} (galaxy 0)");
        println!(
            "  seeds: {:04X} {:04X} {:04X}",
            seeds.s0, seeds.s1, seeds.s2
        );
        println!(
            "  coordinates: ({}, {})",
            seeds.galactic_x(),
            seeds.galactic_y()
        );
        println!("  economy: {}", data.economy);
        println!("  government: {}", data.government);
        println!("  tech level: {}", data.tech_level + 1);
        println!(
            "  population: {} = {whole}.{fraction} billion",
            data.population
        );
        println!("  productivity: {}", data.productivity);
    } else {
        println!("Lave not found in galaxy 0");
    }

    let mut rng = Rng::with_default_seed();
    print!("DORND from DEFAULT_SEED:");
    for _ in 0..8 {
        let r = rng.dornd();
        print!(" {}", r.a);
    }
    println!();

    println!("STATUS: core-online");
}
