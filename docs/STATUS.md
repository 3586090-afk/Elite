# STATUS

Обновлено: 2026-11-28.

## Работает и проверено

- **T01 ACCEPT** (`docs/tasks/T01_VERIFY.ps1`, 9/9 exit 0): числовое ядро,
  DORND, MULTU/SQUA2/LL5, TT54/TT20/TT24, галактика 0, Lave = система 7.
- **T02 ACCEPT** (`docs/tasks/T02_VERIFY.ps1`, 9/9 exit 0): рынок `QQ23`,
  `TT151`/`GVL`/`var`, наличие, цены, трюм, деньги, покупка/продажа.
- `cargo fmt --check`, `cargo check --all-targets`,
  `cargo clippy --all-targets --all-features -- -D warnings` — exit 0.
- **T03 ACCEPT** (`docs/tasks/T03_VERIFY.ps1`, 8/8 exit 0): командир,
  собственный формат сохранения v1, валидация, 13 тестов.
- **T04 ACCEPT** (`docs/tasks/T04_VERIFY.ps1`, 13/13 exit 0): консольный
  вертикальный срез на реальных данных T01–T03 — Lave, рынок, buy/sell,
  достижимые системы, прыжок с расходом топлива и новым рынком,
  атомарное сохранение/загрузка своего формата.
- `cargo test --workspace` — **68 тестов, 0 failed**:
  - 12 numeric (`numeric_fixtures.rs`);
  - 13 market (`market_fixtures.rs`);
  - 13 commander/save (`commander_save.rs`);
  - 1 `dump_galaxy0` (`elite_tools/tests`);
  - 29 `elite_app` (5 start/market, 7 nav/jump, 9 trading, 6 save/load, 2 demo).
- `elite_app`: без аргументов — отчёт T01 (`Lave: system 7`, `STATUS: core-online`);
  `--play` — интерактивный срез; `--demo` — сценарий, `STATUS: t04-demo-ok`.
- `elite_tools dump-galaxy0`: 256 строк, система 0 — `0 2 90 …`,
  система 1 — `1 152 205 …`.
- В `crates/elite_core/src` нет `f32`/`f64`, `unsafe` и внешних зависимостей.
- В `crates/elite_app/src` нет `f32`/`f64`, `unsafe` и внешних зависимостей.

## T02: что именно реализовано

`crates/elite_core/src/market.rs`:
- 17 товаров `QQ23`, `Unit` (t/kg/g), `factor_byte`;
- `Market` с `QQ26` и `AVL`; `from_qq26`, `generate` (один `DORND`);
- `price_byte` (TT151) и `unit_price_tenths = price * 4`;
- `CargoHold` с `CRGO = capacity + 2`, лимитом 200 для kg/g/alien;
- `Wallet` в десятых кредита; `transaction_total` с 16-битным переполнением;
- `buy` (наличие → место → деньги) и `sell_all` (cassette: всё или ничего,
  `AVL` не растёт);
- alien items всегда с нулевым наличием.

Фикстура: `docs/tests/market_expected.json` и
`crates/elite_core/tests/data/market_expected.rs` — независимая Python-модель
`TT151`/`GVL`/`var` (11 случаев economy/QQ26, 17 товаров).

## T03: что именно реализовано

`crates/elite_core/src/commander.rs`:
- `Commander` с полями `NA%`: имя, galaxy, (x,y), CASH, fuel, CargoHold,
  lasers[4], NOMSL, FIST, TALLY, equipment, SVC;
- `jameson()` — JAMESON, Lave (20,173), 1000 десятых, fuel 70, 20 т,
  front pulse 15, missiles 3, legal 0, kills 0, equipment 0, save 128;
- `validate()`, `has_equipment`/`set_equipment`, `CommanderError`.

`crates/elite_core/src/save.rs`:
- свой формат v1: `ELRS` + version 1 + `u16` payload_len + payload + FNV-1a;
- payload 38..44 байта; `SaveGame::{new,to_bytes,from_bytes}`;
- отказы `BadMagic`, `UnsupportedVersion`, `Truncated`, `BadLength`,
  `BadChecksum`, `BadCommander`; на любом входе без паник.

## T04: что именно реализовано

`docs/tasks/T04_vertical_slice.md` — формулы и DEVIATION.

- `crates/elite_app/src/nav.rs`: `QQ8 = 4 * LL5(SQUA2(|dx|) + SQUA2(|dy|/2))`
  по `tt111.asm:238-375`, дальность 70 = 7.0 ly (`hyp.asm`, `tt23.asm`).
- `crates/elite_app/src/game.rs`: `Game` на 256 системах T01; `Commander::jameson()`
  в Lave; рынок `Market::from_qq26(5,0)` на старте и `Market::generate` (один
  `DORND`) после прыжка; `buy`/`sell` через T02; проверки прыжка
  «та же система → 7.0 ly → топливо», `QQ14 -= QQ8`, смена координат и рынка;
  `save_to_path` — `ELRS` T03 во временный файл + `rename`; `load_from_path`.
- `crates/elite_app/src/commands.rs`: разбор команд и переходы без stdin
  (`parse`/`execute`), тестируются напрямую.
- `crates/elite_app/src/demo.rs`: неинтерактивный сценарий на тех же переходах.
- `crates/elite_app/src/main.rs`: `--play`, `--demo`, `--help`; без аргументов —
  отчёт T01, чтобы не сломать T01–T03 VERIFY.
- Тесты: `crates/elite_app/tests/{start_and_market,navigation_and_jump,trading,
  save_load,demo_and_cli}.rs`, 29 шт.

DEVIATION T04: нет полёта/стыковки/карт (`TT22`/`TT23`/`TT103`), выбор системы
по номеру вместо крестиков, стартовый `AVL` считается по `GVL`, а не берётся из
статической таблицы NA%, мис-прыжок не реализован, рынок/`QQ26`/`RNG` не
сохраняются (формат T03 только командир), имена систем — T05.

## Реализовано частично

- Рынок: ядро T02 и текстовый CLI-экран; экранов `TT167`/`TT213`/`TT219` нет.
- Есть одно состояние командира в памяти/файле; торговля между системами
  работает в рамках одного запуска.
- Нет полёта, станции, боя, рендеринга, звука, карт, имён систем.

## Заглушки

- `elite_tools` — `dump-galaxy0`; без подкоманды exit 2.
- `elite_app --play` — только станционное меню: рынок, статус, прыжок, файлы.

## История REWORK

- Qwen сначала не записал файлы, затем выдал T01-версию с `system_seeds` =
  номер твиста и `dump-galaxy0`, печатавшим твисты вместо систем. REWORK
  исправил на `4 * index` и проверил первые строки дампа.
- T02 выполнен ведущим; фикстура и тесты независимы от кода.

## Блокеры

- `git` CLI нет в PATH; используется портативный MinGit
  (`_setup\mingit\cmd\git.exe`). История:
  https://github.com/3586090-afk/Elite, ветка `main`.
- Полной дифференциальной сверки с собранным оригиналом нет: `beebasm`/
  эмулятор не проверены. Эталон — независимая Python-модель 6502-инструкций.
- `docs/source_map.json` не публикуется (индекс комментариев эталона).

## Следующая конкретная задача

**T05 — имена/`ghy`:** `cpl`/`qq16`, имена 256 систем и их использование в
экранах T04. Затем T06 (геометрия/проекция).
