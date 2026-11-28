//! CLI вертикального среза Elite.
//!
//! * без аргументов — отчёт T01 (проверки ядра T01–T03);
//! * `--play` — интерактивная консольная игра;
//! * `--demo` — неинтерактивный сценарий на реальных данных;
//! * `--help` — справка.

use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use elite_app::commands::{execute, parse};
use elite_app::demo::run_demo;
use elite_app::game::Game;
use elite_app::report::core_report;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        None => {
            print!("{}", core_report());
            println!("Вертикальный срез: --play (интерактивно) или --demo (сценарий).");
            ExitCode::SUCCESS
        }
        Some("-h" | "--help" | "help") => {
            print_usage();
            ExitCode::SUCCESS
        }
        Some("--play" | "play") => run_play(),
        Some("--demo" | "demo") => run_demo_mode(),
        Some(other) => {
            eprintln!("Неизвестный аргумент: {other}");
            print_usage();
            ExitCode::from(2)
        }
    }
}

fn print_usage() {
    println!(
        "\
Elite — вертикальный срез T04 (Lave, рынок, прыжок, сохранение).

Использование:
  cargo run -p elite_app                 отчёт числового ядра T01
  cargo run -p elite_app -- --play       интерактивная консольная игра
  cargo run -p elite_app -- --demo       неинтерактивный сценарий
  cargo run -p elite_app -- --help       эта справка"
    );
}

fn run_play() -> ExitCode {
    let mut game = Game::new();
    println!(
        "Elite — вертикальный срез T04. Старт: {} в Lave.",
        game.commander().name
    );
    println!("Введите help для списка команд.");

    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    loop {
        print!("> ");
        if let Err(error) = io::stdout().flush() {
            eprintln!("Ошибка вывода: {error}");
            return ExitCode::FAILURE;
        }

        let line = match lines.next() {
            Some(Ok(line)) => line,
            Some(Err(error)) => {
                eprintln!("Ошибка ввода: {error}");
                break;
            }
            None => break,
        };

        match parse(&line) {
            Ok(command) => {
                let outcome = execute(&mut game, &command);
                println!("{}", outcome.text);
                if outcome.quit {
                    break;
                }
            }
            Err(error) => println!("{error}"),
        }
    }

    ExitCode::SUCCESS
}

fn run_demo_mode() -> ExitCode {
    let stdout = io::stdout();
    let mut lock = stdout.lock();

    match run_demo(&mut lock) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => {
            eprintln!("T04 demo: сценарий разошёлся с ожиданием");
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("Ошибка вывода: {error}");
            ExitCode::FAILURE
        }
    }
}
