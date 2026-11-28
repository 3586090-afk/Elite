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
- `cargo test --workspace` — **39 тестов, 0 failed**:
  - 12 numeric (`numeric_fixtures.rs`);
  - 13 market (`market_fixtures.rs`);
  - 13 commander/save (`commander_save.rs`);
  - 1 `dump_galaxy0` (`elite_tools/tests`).
- `elite_app`: `Lave: system 7`, seeds `AD38 149C 151D`, `(20, 173)`,
  economy 5, government 3, tech level 5, population 25, productivity 7000,
  первые 8 DORND, `STATUS: core-online`.
- `elite_tools dump-galaxy0`: 256 строк, система 0 — `0 2 90 …`,
  система 1 — `1 152 205 …`.
- В `crates/elite_core/src` нет `f32`/`f64`, `unsafe` и внешних зависимостей.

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

## Реализовано частично

- Рынок есть только как ядро; экранов `TT167`/`TT213`/`TT219` нет.
- Нет состояния командира, торгового счёта между системами, UI.
- Нет полёта, станции, боя, рендеринга, звука, сохранений.
- `QQ26` для конкретного визита в игру не подаётся: `Market::generate` берёт
  его из переданного `Rng`.

## Заглушки

- `elite_app` — консольный отчёт T01, не игра.
- `elite_tools` — `dump-galaxy0`; без подкоманды exit 2.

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

**T04 — вертикальный срез:** `elite_app` на реальных данных T01–T03: стартовый
Jameson, Lave, экран рынка, покупка/продажа, выбор достижимой системы,
прыжок, сохранение/загрузка своего формата. Затем T05 (имена/ghy) и T06
(геометрия/проекция).