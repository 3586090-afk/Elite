//! T04: сохранение и загрузка своего формата `ELRS`, атомарность и ошибки.

use std::fs;
use std::path::PathBuf;

use elite_app::game::{galaxy, Game, GameError, SaveFileError};
use elite_app::{execute, parse};
use elite_core::commander::Commander;
use elite_core::save::{SaveError, SaveGame, MAGIC};

fn temp_path(name: &str) -> PathBuf {
    // `CARGO_TARGET_TMPDIR` — каталог внутри workspace (`target/tmp`), который
    // Cargo даёт интеграционным тестам; он всегда доступен на запись, в отличие
    // от системного `%TEMP%` в песочницах вроде DSH (`os error 5`).
    let mut path = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    path.push(format!("elite_t04_{}_{name}.sav", std::process::id()));
    path
}

fn cleanup(path: &PathBuf) {
    let _ = fs::remove_file(path);
    let mut temp = path.as_os_str().to_os_string();
    temp.push(".tmp");
    let _ = fs::remove_file(PathBuf::from(temp));
}

#[test]
fn save_load_round_trip_restores_commander_and_system() {
    let path = temp_path("roundtrip");
    cleanup(&path);

    let mut game = Game::new();
    game.buy(0, 2).expect("buy Food");
    game.jump(55).expect("jump to system 55");
    let saved = game.commander().clone();

    let written = game.save_to_path(&path).expect("save file");
    let bytes = fs::read(&path).expect("saved file is readable");
    assert_eq!(written, bytes.len());
    assert!(bytes.len() > MAGIC.len());
    assert_eq!(&bytes[..4], &MAGIC);
    assert!(!path.with_extension("sav.tmp").exists());

    let loaded = Game::load_from_path(&path).expect("load file");
    assert_eq!(loaded.commander(), &saved);
    assert_eq!(loaded.current_system_number(), 55);
    assert_eq!(loaded.market().economy(), 2);
    assert_eq!(loaded.market().qq26(), 0);

    cleanup(&path);
}

#[test]
fn save_overwrites_existing_file_atomically() {
    let path = temp_path("overwrite");
    cleanup(&path);

    let mut game = Game::new();
    game.save_to_path(&path).expect("first save");
    game.buy(0, 3).expect("buy Food");
    let state = game.commander().clone();
    game.save_to_path(&path)
        .expect("second save over the same file");

    let loaded = Game::load_from_path(&path).expect("load latest save");
    assert_eq!(loaded.commander(), &state);

    cleanup(&path);
}

#[test]
fn load_reports_missing_file_as_io_error() {
    let path = temp_path("missing");
    cleanup(&path);
    let error = Game::load_from_path(&path).expect_err("file does not exist");
    assert!(matches!(error, SaveFileError::Io(_)));
    assert!(error.to_string().contains("ошибка файла"));
}

#[test]
fn load_rejects_bad_magic_truncation_and_checksum() {
    let path = temp_path("bad");
    cleanup(&path);

    fs::write(&path, b"XXXX\x01\x00\x00").expect("bad magic file");
    let error = Game::load_from_path(&path).expect_err("bad magic");
    assert!(matches!(error, SaveFileError::Save(SaveError::BadMagic)));

    fs::write(&path, b"ELRS").expect("truncated file");
    let error = Game::load_from_path(&path).expect_err("truncated");
    assert!(matches!(error, SaveFileError::Save(SaveError::Truncated)));

    let valid = SaveGame::new(Commander::jameson())
        .expect("jameson is valid")
        .to_bytes();
    let mut corrupt = valid.clone();
    let last = corrupt.len() - 1;
    corrupt[last] ^= 0xFF;
    fs::write(&path, &corrupt).expect("checksum-corrupt file");
    let error = Game::load_from_path(&path).expect_err("bad checksum");
    assert!(matches!(error, SaveFileError::Save(SaveError::BadChecksum)));

    cleanup(&path);
}

#[test]
fn load_rejects_valid_save_with_unknown_coordinates() {
    let path = temp_path("unknown");
    cleanup(&path);

    let mut commander = Commander::jameson();
    let existing: Vec<(u8, u8)> = galaxy().iter().map(|info| (info.x, info.y)).collect();
    let (x, y) = (0..=u8::MAX)
        .flat_map(|x| (0..=u8::MAX).map(move |y| (x, y)))
        .find(|position| !existing.contains(position))
        .expect("there is at least one empty coordinate pair");

    commander.system_x = x;
    commander.system_y = y;
    let bytes = SaveGame::new(commander)
        .expect("commander still valid")
        .to_bytes();
    fs::write(&path, &bytes).expect("valid file with unknown system");

    let error = Game::load_from_path(&path).expect_err("unknown system");
    match error {
        SaveFileError::Game(GameError::UnknownSystem { x: got_x, y: got_y }) => {
            assert_eq!((got_x, got_y), (x, y));
        }
        other => panic!("expected Game(UnknownSystem), got {other:?}"),
    }

    cleanup(&path);
}

#[test]
fn save_and_load_commands_use_real_files() {
    let path = temp_path("commands");
    cleanup(&path);

    let mut game = Game::new();
    let save_text = format!("save {}", path.display());
    let saved = execute(&mut game, &parse(&save_text).unwrap());
    assert!(saved.text.contains("Сохранено"));
    assert!(path.exists());

    game.buy(0, 1).expect("buy Food");
    let load_text = format!("load {}", path.display());
    let loaded = execute(&mut game, &parse(&load_text).unwrap());
    assert!(loaded.text.contains("Загружено"));
    assert_eq!(game.commander().cargo.amount(0), 0);

    let missing = format!("load {}", temp_path("no-such-file").display());
    let failed = execute(&mut game, &parse(&missing).unwrap());
    assert!(failed.text.contains("Ошибка загрузки"));

    cleanup(&path);
}
