//! CLI вертикального среза Elite.
//!
//! * без аргументов — отчёт T01 (проверки ядра T01–T03);
//! * `--play` — интерактивная консольная игра;
//! * `--demo` — неинтерактивный сценарий на реальных данных;
//! * `--scene <name>` — отчёт сцены проекции (T06);
//! * `--station [name]` — отчёт сцены станции Coriolis (T09-A);
//! * `--flight` — flight demo (T07);
//! * `--dock` — демо стыковки со станцией (T09-B);
//! * `--dock-test` — три сценария стыковки T09-C + статусная строка;
//! * `--voice` — голосовой канал T08 (stdin + TCP 127.0.0.1:47890);
//! * `--help` — справка.

use std::io::{self, BufRead, Write};
use std::process::ExitCode;
use std::sync::mpsc;
use std::thread;

use elite_app::commands::{execute, parse};
use elite_app::demo::run_demo;
use elite_app::dock_demo::dock_lines;
use elite_app::dock_test::{
    dock_test_aimed_lines, dock_test_hostile_lines, dock_test_no_station_lines,
};
use elite_app::flight_demo::flight_lines;
use elite_app::game::Game;
use elite_app::render::{scene_report, station_lines, station_report};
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
        Some("--scene" | "scene") => run_scene_mode(args.get(1).map(String::as_str)),
        Some("--station" | "station") => run_station_mode(args.get(1).map(String::as_str)),
        Some("--flight" | "flight") => run_flight_mode(),
        Some("--dock" | "dock") => run_dock_mode(),
        Some("--dock-test" | "dock-test") => run_dock_test_mode(),
        Some("--voice" | "voice") => run_voice(),
        Some("--sound" | "sound") => run_sound_mode(args.get(1).map(String::as_str)),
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
  cargo run -p elite_app -- --flight       deterministic flight demo (T07)
  cargo run -p elite_app -- --dock       демо стыковки со станцией (T09-B)
  cargo run -p elite_app -- --dock-test  три сценария стыковки T09-C + STATUS
  cargo run -p elite_app -- --voice       голосовой TCP-канал (T08)
  cargo run -p elite_app -- --scene <name>   scene report: front, rear, near, side, outside_fov_x, far, behind, yaw_45, pitch_minus_45
  cargo run -p elite_app -- --station [name]   station report: те же сцены; без имени — все 9 + STATUS (T09-A)
  cargo run -p elite_app -- --help       эта справка"
    );
}

fn run_scene_mode(name: Option<&str>) -> ExitCode {
    let scene = match name {
        None => {
            eprintln!("--scene requires a scene name");
            print_usage();
            return ExitCode::from(2);
        }
        Some(scene) => scene,
    };

    match scene_report(scene) {
        None => {
            eprintln!("No such scene: {scene}");
            eprintln!(
                "Known scenes: {}",
                elite_core::ships::SCENE_NAMES.join(", "),
            );
            ExitCode::from(2)
        }
        Some(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
    }
}

fn run_station_mode(name: Option<&str>) -> ExitCode {
    let name = match name {
        None => {
            for line in station_lines() {
                println!("{line}");
            }
            return ExitCode::SUCCESS;
        }
        Some(name) => name,
    };

    match station_report(name) {
        None => {
            eprintln!("No such station scene: {name}");
            eprintln!(
                "Known scenes: {}",
                elite_core::ships::SCENE_NAMES.join(", "),
            );
            ExitCode::from(2)
        }
        Some(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
    }
}

fn run_flight_mode() -> ExitCode {
    for line in flight_lines() {
        println!("{line}");
    }
    ExitCode::SUCCESS
}

/// `--dock` (T09-B): печатает сценарии стыковки [`dock_lines`] построчно,
/// последняя строка — `STATUS: t09b-dock-ok`.
fn run_dock_mode() -> ExitCode {
    for line in dock_lines() {
        println!("{line}");
    }
    ExitCode::SUCCESS
}

/// `--dock-test` (T09-C): печатает три сценария стыковки T09-C
/// ([`elite_app::dock_test`]) — `aimed`, `no-station`, `hostile`; последняя
/// строка — [`elite_app::dock_test::STATUS_LINE`].
fn run_dock_test_mode() -> ExitCode {
    let mut lines: Vec<String> = vec![];
    lines.extend(dock_test_aimed_lines());
    lines.extend(dock_test_no_station_lines());
    lines.extend(dock_test_hostile_lines());

    for line in &lines {
        println!("{line}");
    }
    println!("{}", elite_app::dock_test::STATUS_LINE);
    ExitCode::SUCCESS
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

/// Сообщение в главный цикл `--voice`: строка stdin, EOF на stdin или
/// распознанная фраза из TCP.
enum Message {
    Stdin(String),
    StdinEof,
    Voice(String),
}

fn run_voice() -> ExitCode {
    let mut game = Game::new();
    println!(
        "Elite — вертикальный срез T04. Старт: {} в Lave.",
        game.commander().name
    );
    println!("Введите help для списка команд.");

    let (tx, rx) = mpsc::channel::<Message>();

    let voice_bound = match elite_app::voice::spawn_server({
        let tx = tx.clone();
        move |line| {
            let _ = tx.send(Message::Voice(line));
        }
    }) {
        Some(_handle) => {
            println!("voice: listening on 127.0.0.1:47890");
            true
        }
        None => {
            println!("voice: unavailable");
            false
        }
    };

    let stdin_tx = tx.clone();
    thread::spawn(move || {
        let stdin = io::stdin();
        for line in stdin.lock().lines() {
            match line {
                Ok(line) => {
                    if stdin_tx.send(Message::Stdin(line)).is_err() {
                        return;
                    }
                }
                Err(_) => break,
            }
        }
        let _ = stdin_tx.send(Message::StdinEof);
    });

    while let Ok(message) = rx.recv() {
        match message {
            Message::Stdin(line) => match parse(&line) {
                Ok(command) => {
                    let outcome = execute(&mut game, &command);
                    println!("{}", outcome.text);
                    if outcome.quit {
                        return ExitCode::SUCCESS;
                    }
                }
                Err(error) => println!("{error}"),
            },
            // Без TCP (деградация) EOF завершает игру, как в обычном --play.
            // С живым TCP-каналом ждём команду из сокета.
            Message::StdinEof => {
                if !voice_bound {
                    break;
                }
            }
            Message::Voice(line) => {
                let command = match parse(&line) {
                    Ok(command) => command,
                    Err(_) => match elite_app::voice::normalize_phrase(&line) {
                        Some(normalized) => match parse(normalized) {
                            Ok(command) => command,
                            Err(_) => {
                                println!("voice: unknown phrase \"{line}\"");
                                continue;
                            }
                        },
                        None => {
                            println!("voice: unknown phrase \"{line}\"");
                            continue;
                        }
                    },
                };
                let outcome = execute(&mut game, &command);
                println!("{}", outcome.text);
                if outcome.quit {
                    return ExitCode::SUCCESS;
                }
            }
        }
    }

    ExitCode::SUCCESS
}

fn run_sound_mode(name: Option<&str>) -> ExitCode {
    let event = match name {
        Some("laser") => elite_app::sound::SoundEvent::Laser,
        Some("missile") => elite_app::sound::SoundEvent::Missile,
        Some("hit") => elite_app::sound::SoundEvent::Hit,
        Some("docked") => elite_app::sound::SoundEvent::Docked,
        Some("jump") => elite_app::sound::SoundEvent::Jump,
        Some("ecm") => elite_app::sound::SoundEvent::Ecm,
        Some("alarm") => elite_app::sound::SoundEvent::Alarm,
        _ => {
            eprintln!("--sound requires: laser|missile|hit|docked|jump|ecm|alarm");
            return ExitCode::from(2);
        }
    };
    let path = elite_app::sound::file_name(event);
    if let Err(error) = std::fs::write(path, elite_app::sound::wav_bytes(event)) {
        eprintln!("sound: {error}");
        return ExitCode::FAILURE;
    }
    println!("sound: wrote {path}");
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
