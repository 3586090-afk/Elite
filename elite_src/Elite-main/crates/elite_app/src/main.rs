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
        Some("--wire" | "wire") => run_wire(),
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


/// `--wire`: TCP-сервер для Godot-клиента (127.0.0.1:47891).
/// Протокол построчный: команды через `parse`/`execute`, плюс
/// `state` (одна строка состояния) и `flight <roll> <pitch> <accel>`
/// (тик полёта, ориентация/DELTA синхронизируются в `Game`).
fn run_wire() -> ExitCode {
    use std::io::{BufRead, Write};
    use std::net::TcpListener;
    let listener = match TcpListener::bind("127.0.0.1:47891") {
        Ok(l) => l,
        Err(e) => { eprintln!("wire: bind failed: {e}"); return ExitCode::FAILURE; }
    };
    println!("wire: listening on 127.0.0.1:47891");
    let mut game = Game::new();
    game.set_station_approach(Some(elite_core::docking::StationApproach { position: [60, 30, 320], hostile: false }));
    let mut flight = elite_core::flight::FlightState::new_front();
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        let mut reader = std::io::BufReader::new(stream.try_clone().unwrap());
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {}
            }
            let words: Vec<&str> = line.split_whitespace().collect();
            let reply = if words.first() == Some(&"state") {
                let c = game.combat();
                let stn = game.station_approach().map(|a| a.position).unwrap_or([0, 0, 0]);
                let enemy = game.enemy().map(|e| e.position).unwrap_or([0, 0, 0]);
                format!("STATE energy={} shield={} hull={} fuel={} speed={} docked={} system={} cash={} missiles={} station={},{},{} enemy={},{},{} nose={},{},{} pos={},{},{}",
                    c.energy, c.shield, c.hull, game.commander().fuel, flight.speed,
                    game.docked() as u8, game.current_system_number(), game.commander().cash_tenths, game.commander().missiles,
                    stn[0], stn[1], stn[2], enemy[0], enemy[1], enemy[2],
                    flight.orientation.nose[0], flight.orientation.nose[1], flight.orientation.nose[2],
                    flight.position[0], flight.position[1], flight.position[2])
            } else if words.first() == Some(&"flight") && words.len() == 4 {
                let (r, p, a) = (words[1].parse::<i32>().unwrap_or(0), words[2].parse::<i32>().unwrap_or(0), words[3].parse::<i32>().unwrap_or(0));
                flight.tick(r, p, a);
                game.set_orientation(flight.orientation);
                game.set_dock_delta(flight.speed);
                if flight.speed > 0 && !game.docked() {
                    if let Some(ap) = game.station_approach().copied() {
                        let nose = flight.orientation.nose;
                        if nose[2] < -20000 {
                            let z = (ap.position[2] - i32::from(flight.speed)).clamp(20, 400);
                            let x = (ap.position[0] + nose[0] / 4096).clamp(-120, 120);
                            let y = (ap.position[1] + nose[1] / 4096).clamp(-120, 120);
                            game.set_station_approach(Some(elite_core::docking::StationApproach { position: [x, y, z], hostile: ap.hostile }));
                        }
                    }
                }
                "OK".to_string()
            } else {
                match parse(line.trim()) {
                    Ok(cmd) => execute(&mut game, &cmd).text,
                    Err(e) => e.to_string(),
                }
            };
            if writeln!(stream, "{reply}").is_err() { break; }
            let _ = stream.flush();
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
