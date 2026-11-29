//! Неинтерактивный сценарий T04: реальные данные и переходы через те же
//! [`crate::commands::execute`], что и интерактивный режим.
//!
//! Сценарий ничего не выдумывает: команды идут в [`Game`], а ожидаемые отказы
//! проверяются по тексту. Файл сохранения пишется во временный каталог и
//! удаляется в конце.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::commands::{execute, parse};
use crate::game::Game;

/// Одна строка сценария и ожидание: `true` — команда должна пройти,
/// `false` — должна вернуть реальную ошибку (`Отказ`/`RANGE?`).
type DemoStep = (String, bool);

/// Прогнать сквозной сценарий и напечатать его в `out`.
///
/// Возвращает `Ok(true)`, если все переходы и проверки состояния совпали;
/// `Ok(false)` — если сценарий разошёлся с ожиданием.
pub fn run_demo(out: &mut impl Write) -> io::Result<bool> {
    let mut game = Game::new();
    let save_path = demo_save_path();
    let save_line = format!("save {}", save_path.display());

    let script: Vec<DemoStep> = vec![
        ("status".to_string(), true),
        ("market".to_string(), true),
        ("nav".to_string(), true),
        ("buy 0 2".to_string(), true),    // Food на Lave
        ("buy 2 200".to_string(), false), // NoStock: радиоактивных мало
        ("buy 5 10".to_string(), false),  // NoCash: 10 люксов дороже 100 Cr
        ("status".to_string(), true),
        ("sell 0".to_string(), true),
        ("sell 0".to_string(), false),  // NoCargo
        ("jump 55".to_string(), true),  // ближайшая система, 3.6 ly
        ("jump 55".to_string(), false), // SameSystem
        ("jump 0".to_string(), false),  // OutOfRange, далеко
        ("status".to_string(), true),
        ("market".to_string(), true),
        (save_line.clone(), true),
        ("buy 1 1".to_string(), true), // меняем состояние после сохранения
        (format!("load {}", save_path.display()), true),
        ("status".to_string(), true),
        ("quit".to_string(), true),
    ];

    writeln!(
        out,
        "T04 demo: Jameson в Lave, рынок, сделки, прыжок, сохранение и загрузка"
    )?;

    let mut all_steps_ok = true;
    let mut saved_state = None;

    for (line, expect_ok) in &script {
        writeln!(out, "\n> {line}")?;
        let command = match parse(line) {
            Ok(command) => command,
            Err(error) => {
                writeln!(out, "Ошибка разбора сценария: {error}")?;
                all_steps_ok = false;
                continue;
            }
        };
        let outcome = execute(&mut game, &command);
        writeln!(out, "{}", outcome.text)?;

        let failed_text = outcome.text.contains("Отказ")
            || outcome.text.contains("RANGE?")
            || outcome.text.contains("Ошибка")
            || outcome.text.contains("невозможен");
        if failed_text == *expect_ok {
            all_steps_ok = false;
            writeln!(
                out,
                "(сценарий: ожидался {} результата, получен другой)",
                if *expect_ok {
                    "успешный"
                } else {
                    "отказ"
                }
            )?;
        }
        if line == &save_line {
            saved_state = Some((game.commander().clone(), game.current_system_number()));
        }
        if outcome.quit {
            break;
        }
    }

    let file_removed = fs::remove_file(&save_path).is_ok();
    let temp_removed = fs::remove_file(temp_path(&save_path)).is_err();

    let state_restored = match saved_state {
        Some((commander, system)) => {
            game.commander() == &commander && game.current_system_number() == system
        }
        None => false,
    };

    let ok = all_steps_ok && file_removed && temp_removed && state_restored;
    writeln!(
        out,
        "\nСценарий: шаги {}, файл сохранения {}, временный файл {}, состояние после загрузки {}",
        if all_steps_ok { "ok" } else { "FAIL" },
        if file_removed {
            "удалён"
        } else {
            "остался"
        },
        if temp_removed {
            "удалён"
        } else {
            "остался"
        },
        if state_restored {
            "совпало"
        } else {
            "не совпало"
        },
    )?;
    writeln!(
        out,
        "STATUS: {}",
        if ok { "t04-demo-ok" } else { "t04-demo-failed" }
    )?;
    Ok(ok)
}

fn demo_save_path() -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let name = format!("elite_t04_demo_{}_{stamp}.sav", std::process::id());

    // В песочницах (например, DSH) запись в системный %TEMP% может быть
    // запрещена для бинарников, запущенных из workspace; тогда пишем рядом.
    let mut directory = std::env::temp_dir();
    let probe = directory.join("elite_demo_probe.tmp");
    if fs::write(&probe, b"probe").is_err() {
        directory = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    } else {
        let _ = fs::remove_file(&probe);
    }

    directory.join(name)
}

fn temp_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".tmp");
    PathBuf::from(name)
}
