# STATE PROMPT v3 (compact, verified-only)

## Задача

Port Elite (BBC Micro cassette, 1984, 6502 assembler) → **Rust**, gameplay-authentic,
single-player. No server/DB/auth/chat/multiplayer. «Rush» = Rust; старый
web-scaffold `elite-rush/` игнорируется.

Рабочая директория: `C:\Users\Darlock\Desktop\Elit NEW\elite-rust\`.
Эталон (READ-ONLY, никогда не редактировать):
`C:\Users\Darlock\Desktop\Elit NEW\elite-source-code-library-main\`.

## Окружение (проверено)

- rustc/cargo 1.99.1, stable MSVC; `cargo build`/link работают.
- `rustfmt`, `clippy` доступны.
- **`git` CLI нет в PATH**, но есть портативный MinGit
  (`_setup\mingit\cmd\git.exe`); репозиторий:
  https://github.com/3586090-afk/Elite. `beebasm`/эмулятор не проверены.
- Windows PowerShell 5.1 есть, `pwsh` нет. Приёмка T01 запускается:
  `powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T01_VERIFY.ps1"`.

## Референс

`library/common/main/` — общий BBC/6502 код; `library/cassette/` — основной
платформенный эталон; `versions/` — 10 готовых деревьев версий.
Версия зафиксирована: **BBC Micro cassette** (`docs/REFERENCE_VERSION.md`).

## Подтверждённые факты (путь:строка)

- **DORND** RNG, 4 байта `RAND`: `common/main/subroutine/dornd.asm:41-57`.
  24 шага от seed `49 53 78 6C` совпадают с независимой моделью.
- **TT54**: `tt54.asm:35-67`; **TT20** = 4 twist: `tt20.asm:17-28`.
- **TT24**: `tt24.asm:28-124`; формулы economy/gov/tech/pop/productivity.
- **Координаты**: x=s1_hi, y=s0_hi (`tt23.asm:524-528`, `tt111.asm:93-96`).
- **Система = 4 twist**; `TT111` крутит 256 систем. **Lave = система 7**
  (28 twist), seeds `0xAD38/0x149C/0x151D`, (20,173), econ 5, gov 3,
  tech 4, pop 25, productivity 7000.
- **Имя** `LAVE` подтверждено независимо через `cpl.asm` + `qq16.asm`.
- Стартовый командир: `na_per_cent-na2_per_cent.asm:118-133` (Lave, seeds,
  100 Cr, fuel 70).
- Права: `README.md:120-128` — лицензии нет, «No other use is permitted».

## Сделано

- T01 **ACCEPT**: workspace, `elite_core` (math/rng/universe), `elite_app`,
  `elite_tools`, 12 тестов, `T01_VERIFY.ps1` 9/9 exit 0.
- T02 **ACCEPT**: `elite_core::market` (QQ23/TT151/GVL/var/TNPR, CargoHold,
  Wallet), 13 тестов, `T02_VERIFY.ps1` 9/9 exit 0.
- T03 **ACCEPT**: `elite_core::commander` + `save` (свой ELRS v1, FNV-1a),
  13 тестов, `T03_VERIFY.ps1` 8/8 exit 0. Всего 39 тестов.
- Исполнитель Qwen сначала упал, затем выдал версию с ошибкой индексации
  (`dump-galaxy0` печатал твисты, а не системы). REWORK ведущего исправил:
  `system_seeds(n)` = `4*n` твистов, `twisted_times` только для сырых твистов.
- Исправлена ошибка старой спеки: система = 4 twist, Lave = 7, а не 28.
- Фикстуры: `galaxy0_systems_expected.rs` (256 систем), `market_expected.rs`
  (11 случаев economy/QQ26).
- Документы: `STATUS`, `DECISIONS`, `FIDELITY`, `NUMERIC_SEMANTICS`,
  `SOURCE_MAP`, `DATA_LAYOUTS`, `ARCHITECTURE_ORIGINAL/RUST`, `TESTING`,
  `KNOWN_DIFFERENCES`, `ROADMAP`, `REFERENCE_VERSION`, `RIGHTS_AND_ASSETS`.
- Git: портативный MinGit, репозиторий `3586090-afk/Elite`, ветка `main`.

## Следующее

1. **T04 — вертикальный срез.** `elite_app` на реальных данных: Jameson,
   Lave, рынок, покупка/продажа, выбор системы, прыжок, save/load (temp+rename).
2. T05 — имена `cpl`/`QQ16` и galactic hyperdrive.
3. T06+ — геометрия, проекция, полёт, станция, стыковка, бой.

## Правила

- Никаких внешних крейтов; только std.
- В `elite_core` нет `f32`/`f64`, `unsafe`; переполнения — wrapping/маски.
- Не менять эталонные фикстуры и эталонный репозиторий.
- Ожидаемые значения — только из независимой модели/документированного
  источника, не из кода под тестом.
- В отчётах: CONFIRMED / HYPOTHESIS / UNKNOWN / DEVIATION + путь:строка.
- Не называть консольный отчёт игрой; см. `KNOWN_DIFFERENCES.md`.