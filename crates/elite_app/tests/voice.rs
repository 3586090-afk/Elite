//! T08: голосовой канал — нормализация ASCII-фраз и TCP-сервер команд.
//!
//! Тесты не трогают «боевой» `VOICE_PORT` (47890) и не создают файлов: сервер
//! всегда поднимается на эфемерном порту `bind_on(0)`, а адрес забирается из
//! `local_addr()`. Сеть ограничена петлёй `127.0.0.1`.

use std::io::Write;
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use elite_app::game::Game;
use elite_app::voice::{normalize_phrase, spawn_server_on, VoiceServer};
use elite_app::{execute, parse, Command, CommandError};

/// Фразы, которые обязаны попадать в канонические команды.
#[test]
fn normalize_phrase_covers_english_phrases() {
    let cases: [(&str, &str); 19] = [
        ("ecm", "ecm"),
        ("ecm system", "ecm"),
        ("anti-missile system", "ecm"),
        ("missile", "missile"),
        ("launch missile", "missile"),
        ("fire missile", "missile"),
        ("open fire", "fire"),
        ("laser", "fire"),
        ("dock", "dock"),
        ("docking", "dock"),
        ("hyperspace", "jump"),
        ("hyperjump", "jump"),
        ("repair", "repair"),
        ("market", "market"),
        ("status", "status"),
        ("nav", "nav"),
        ("save", "save"),
        ("load", "load"),
        ("quit", "quit"),
    ];

    for (input, expected) in cases {
        assert_eq!(
            normalize_phrase(input),
            Some(expected),
            "фраза {input:?} должна нормализоваться в {expected:?}"
        );
    }

    // Регистр не важен: вход приводится к нижнему регистру.
    assert_eq!(normalize_phrase("OPEN FIRE"), Some("fire"));
    assert_eq!(normalize_phrase("Ecm System"), Some("ecm"));
    // Лишние пробелы схлопываются в один.
    assert_eq!(normalize_phrase("  anti   missile  "), Some("ecm"));

    // Кириллица в таблицу не входит: честный None, без транслитерации.
    assert_eq!(normalize_phrase("посадка"), None);
    assert_eq!(normalize_phrase("открыть огонь"), None);
    assert_eq!(normalize_phrase("привет"), None);
}

/// Неизвестные фразы и пустая строка не дают команды.
#[test]
fn normalize_phrase_rejects_unknown() {
    assert_eq!(normalize_phrase("hello world"), None);
    // Несколько команд в одной фразе не склеиваются.
    assert_eq!(normalize_phrase("fire missile now"), None);
    assert_eq!(normalize_phrase(""), None);
    assert_eq!(normalize_phrase("   "), None);
}

/// Реальный TCP-клиент: `dock\n` доходит до handler, исполняется и меняет игру.
#[test]
fn tcp_dock_executes_command() {
    let server = VoiceServer::bind_on(0).expect("bind эфемерного порта");
    let port = server.local_addr().expect("local_addr").port();

    let game = Arc::new(Mutex::new(Game::new()));
    let texts = Arc::new(Mutex::new(Vec::<String>::new()));

    let game_for_handler = Arc::clone(&game);
    let texts_for_handler = Arc::clone(&texts);
    // Сервер живёт в своём потоке; `serve` бесконечен, поэтому JoinHandle не ждём.
    let _server_thread = thread::spawn(move || {
        server.serve(move |line| {
            if let Ok(cmd) = parse(&line) {
                let mut game = game_for_handler.lock().expect("lock game");
                let outcome = execute(&mut game, &cmd);
                texts_for_handler
                    .lock()
                    .expect("lock texts")
                    .push(outcome.text);
            }
        });
    });

    let mut client =
        TcpStream::connect(("127.0.0.1", port)).expect("подключение к голосовому серверу");
    client.write_all(b"dock\n").expect("запись dock");
    client.flush().expect("flush");

    // Полинг до 3 с: ждём и флаг в игре, и текст в handler — handler сначала
    // исполняет команду и только потом складывает текст, поэтому проверяем оба
    // условия, иначе возможна гонка на самом последнем шаге.
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        let docked = game.lock().expect("lock game").docked();
        let recorded = texts
            .lock()
            .expect("lock texts")
            .iter()
            .any(|text| text == "DOCKED");
        if docked && recorded {
            break;
        }
        if Instant::now() >= deadline {
            panic!(
                "сервер на порту {port} не исполнил dock за 3 с (docked = {docked}, text = {recorded})"
            );
        }
        thread::sleep(Duration::from_millis(20));
    }

    let status = game.lock().expect("lock game").status_text();
    assert!(
        status.contains("DOCKED"),
        "status_text должен содержать DOCKED, получено: {status}"
    );
    let texts = texts.lock().expect("lock texts");
    assert!(
        texts.iter().any(|text| text == "DOCKED"),
        "handler должен записать текст DOCKED, получено: {texts:?}"
    );

    drop(client); // клиент закрывается по Drop
}

/// Занятый порт: второй bind/spawn честно отказывает, после drop порт свободен.
#[test]
fn voice_server_reports_busy_port() {
    let server = VoiceServer::bind_on(0).expect("первый bind");
    let port = server.local_addr().expect("local_addr").port();

    assert!(
        VoiceServer::bind_on(port).is_err(),
        "второй bind на занятый порт {port} обязан вернуть ошибку"
    );
    assert!(
        spawn_server_on(port, |_| {}).is_none(),
        "spawn_server_on на занятый порт {port} обязан вернуть None"
    );

    drop(server);

    // Windows освобождает слушающий сокет сразу после drop; небольшой запас
    // времени на всякий случай, чтобы тест не был флейки на медленной машине.
    let deadline = Instant::now() + Duration::from_secs(1);
    loop {
        match VoiceServer::bind_on(port) {
            Ok(freed) => {
                let addr = freed.local_addr().expect("local_addr освобождённого порта");
                assert_eq!(addr.port(), port, "освободился именно порт {port}");
                break;
            }
            Err(error) => {
                if Instant::now() >= deadline {
                    panic!("порт {port} не освободился после drop: {error}");
                }
                thread::sleep(Duration::from_millis(20));
            }
        }
    }
}

/// Клавиатурные команды продолжают разбираться наравне с голосовыми.
#[test]
fn keyboard_commands_still_parse() {
    // Старый набор T04.
    assert_eq!(parse("status"), Ok(Command::Status));
    assert_eq!(parse("market"), Ok(Command::Market));
    assert_eq!(parse("nav"), Ok(Command::Nav));
    assert_eq!(parse("help"), Ok(Command::Help));
    assert_eq!(parse("quit"), Ok(Command::Quit));
    assert_eq!(parse("buy 3 2"), Ok(Command::Buy { item: 3, qty: 2 }));
    assert_eq!(parse("sell 0"), Ok(Command::Sell { item: 0 }));
    assert_eq!(parse("jump 7"), Ok(Command::Jump { system: 7 }));

    // Новый набор T08.
    assert_eq!(parse("ecm"), Ok(Command::Ecm));
    assert_eq!(parse("missile"), Ok(Command::Missile));
    assert_eq!(parse("fire"), Ok(Command::Fire));
    assert_eq!(parse("dock"), Ok(Command::Dock));
    assert_eq!(parse("repair"), Ok(Command::Repair));

    // Неизвестное слово — именно Unknown с исходным написанием.
    assert_eq!(parse("zzz"), Err(CommandError::Unknown("zzz".to_string())));
}

/// Стыковка выставляет флаг и текст, заглушка T08 отвечает, прыжок сбрасывает флаг.
#[test]
fn dock_flag_status_and_jump_reset() {
    let mut game = Game::new();

    let docked = execute(&mut game, &parse("dock").expect("parse dock"));
    assert_eq!(docked.text, "DOCKED");
    assert!(game.docked(), "dock обязан выставить флаг");
    assert!(
        game.status_text().contains("DOCKED"),
        "status_text после стыковки обязан содержать DOCKED"
    );

    // ECM в этом срезе — заглушка, но стыковку она не снимает.
    let ecm = execute(&mut game, &parse("ecm").expect("parse ecm"));
    assert_eq!(ecm.text, "ECM не установлен."); // T10-A: реальный ECM, а не заглушка
    assert!(game.docked(), "заглушка ECM не снимает стыковку");

    // В DOCKED прыжок запрещён (T10-A): сначала вылет.
    let target = game
        .reachable_systems()
        .first()
        .map(|candidate| candidate.info.number)
        .expect("из Lave есть достижимые системы");
    assert_eq!(game.jump(target), Err(elite_app::JumpError::Docked));
    execute(&mut game, &parse("launch").expect("parse launch"));

    // Успешный прыжок в первую достижимую систему сбрасывает флаг.
    let target = game
        .reachable_systems()
        .first()
        .map(|candidate| candidate.info.number)
        .expect("из Lave есть достижимые системы");
    game.jump(target)
        .expect("достижимая система обязана приниматься");

    assert!(!game.docked(), "после прыжка командир не пристыкован");
    assert!(
        !game.status_text().contains("DOCKED"),
        "status_text после прыжка не должен содержать DOCKED"
    );
}
