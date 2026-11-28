//! Утилиты этапа T01: текстовый дамп галактики 0 из детерминированного ядра.

use elite_core::universe::Seeds;
use std::process::exit;

fn usage() {
    eprintln!("usage: elite_tools <subcommand>");
    eprintln!("  dump-galaxy0  print 256 systems: index x y economy government tech population productivity");
}

fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("dump-galaxy0") => {
            for index in 0..=255u8 {
                let seeds = Seeds::system_seeds(index);
                let data = seeds.system_data();
                println!(
                    "{index} {} {} {} {} {} {} {}",
                    seeds.galactic_x(),
                    seeds.galactic_y(),
                    data.economy,
                    data.government,
                    data.tech_level,
                    data.population,
                    data.productivity
                );
            }
        }
        Some(other) => {
            eprintln!("unknown subcommand: {other}");
            usage();
            exit(2);
        }
        None => {
            usage();
            exit(2);
        }
    }
}
