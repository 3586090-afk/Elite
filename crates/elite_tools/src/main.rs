//! Утилиты этапа T01: текстовый дамп галактики 0 из детерминированного ядра.

use std::process::exit;

fn usage() {
    eprintln!("usage: elite_tools <subcommand>");
    eprintln!("  dump-galaxy0  print 256 systems: index x y economy government tech population productivity");
}

fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("dump-galaxy0") => {
            for line in elite_tools::dump_galaxy0() {
                println!("{line}");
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
