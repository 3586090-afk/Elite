# STATUS

Обновлено: 2026-11-29.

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
- **T05 ACCEPT** (`docs/tasks/T05_VERIFY.ps1`, 10/10 exit 0): имена систем
  (`cpl`/`QQ16`) и galactic hyperdrive (`ghy`/`QQ21`): 256 имён против
  независимой Python-модели, `LAVE` = система 7, `TIBEDIED` = 0, ROL шести
  байтов `QQ21`, `GCNT = (GCNT + 1) & 7`, 8 прыжков = исходные сида,
  прибытие `(96, 96)`.
- **T06 ACCEPT** (`docs/tasks/T06_VERIFY.ps1`, 16/16 exit 0): геометрия Viper
  (15 вершин / 20 рёбер / 7 нормалей), проекция с normalise/z>=4, отсечение
  всего корабля (45° FOV), back-face culling, 9 детерминированных сцен и
  `elite_app --scene <name>`; все числа сверяются с независимой Python-моделью.
- Все приёмки прогоняются одной командой:
  `powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T05_VERIFY.ps1"`
  (внутри вызывает `T04_VERIFY.ps1`, а тот — `T01`–`T03`).
- `cargo test --workspace` — **102 теста, 0 failed**:
  - 12 numeric (`numeric_fixtures.rs`);
  - 13 market (`market_fixtures.rs`);
  - 13 commander/save (`commander_save.rs`);
  - 13 names (`names_fixtures.rs`);
  - 12 ship geometry (`ship_geometry.rs`);
  - 1 `dump_galaxy0` (`elite_tools/tests`);
  - 38 `elite_app` (5 start/market, 9 nav/jump, 9 trading, 6 save/load,
    6 render scenes, 3 demo/CLI).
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
  save_load,demo_and_cli}.rs`, 31 шт.

DEVIATION T04: нет полёта/стыковки/карт (`TT22`/`TT23`/`TT103`), выбор системы
по номеру вместо крестиков, стартовый `AVL` считается по `GVL`, а не берётся из
статической таблицы NA%, мис-прыжок не реализован, рынок/`QQ26`/`RNG` не
сохраняются (формат T03 только командир), имена систем — T05.

## T05: что именно реализовано

`crates/elite_core/src/universe.rs` (без экранов, чистые целочисленные функции):

- `system_name(&Seeds) -> String` — `cpl.asm:17-98`: 3 итерации, если бит 6
  `s0_lo` сброшен, иначе 4 (`LDY #3` / `DEY`); токен = `s2_hi & 0x1F`
  читается ДО `TT54`; токен 0 пропускается (`cpl.asm:58-59`), иначе
  `QQ16[token]`; входные сида не мутируются (backup/restore `QQ19`);
- `QQ16_TOKENS: [&str; 32]` — токены 128..159 (`qq16.asm:24-55`), `[0] = "AL"`;
- `rotate_galaxy_seeds` — один `ROL` каждого из 6 байтов `QQ21`
  (`ghy.asm:227-239`), `galaxy_seeds_after_jumps(u8)` с циклом 8;
- `next_galaxy_count(u8) = (GCNT + 1) & 7` (`ghy.asm:204-210`);
- `GALACTIC_HYPERSPACE_ARRIVE = (96, 96)` (`ghy.asm:270-276`).

Фикстура `crates/elite_core/tests/data/names_expected.rs` (256 имён + 8 наборов
`QQ21`) генерируется `docs/tasks/T05_gen_names.py` — независимой моделью 6502.
Тесты: `crates/elite_core/tests/names_fixtures.rs`, 13 шт.; `LAVE` = система 7,
`TIBEDIED` = 0, `TIONISLA` = 124, все 256 имён против Python-модели.

DEVIATION T05 (§2.4 спеки): имена пока не используются в экранах `elite_app`
(это отдельная задача), `GHYP`-оборудование/одноразовость/`FIST = 0` —
уровень приложения и полёта, кассетный баг `ghy.asm:296-314` не переносится.

## T06: что именно реализовано

`crates/elite_core/src/ships.rs` (поверх данных T06-A):

- `Matrix3` и точные матрицы `IDENTITY`, `YAW_180`, `YAW_45`,
  `PITCH_MINUS_45`, `ROLL_90` (элемент = `256 * компонент`);
- `ShipPose { centre: [i32; 3], orientation: Matrix3 }`;
- `tdiv` — целочисленное деление к нулю; `normalise_point` — сдвиги вправо
  до 8-битных компонент (не более 16 раз) и `z >= 4`;
- `project_ship` — отсечение центра (`Behind`/`Far`/`OutsideFovX`/
  `OutsideFovY`, 45° FOV), экран `(128 + 256*x/z, 96 - 256*y/z)`, видимость
  грани по знаку `dot(n_w, centre)`, видимость ребра `faces[f1] || faces[f2]`;
- `scene_pose` и `SCENE_NAMES` — 9 детерминированных сцен §4.6.

`crates/elite_app/src/render.rs`:

- `Line`, `Wireframe`, `render_ship`, `render_scene`, `scene_report`
  (`scene <name>: visible|hidden(<reason>), faces <...|none>, edges N/20`);
- `elite_app --scene <name>` печатает отчёт; без аргументов — прежний отчёт T01.

Тесты: `crates/elite_core/tests/ship_geometry.rs` — 12 (включая сверку всех
9 сцен с фикстурой `viper_projection_expected.rs`), `crates/elite_app/tests/
render_scenes.rs` — 6, плюс `--scene front` в `demo_and_cli.rs`.
Фикстура генерируется независимой Python-моделью `T06_gen_projection.py`
(`--check` в приёмке).

## Реализовано частично

- Рынок: ядро T02 и текстовый CLI-экран; экранов `TT167`/`TT213`/`TT219` нет.
- Есть одно состояние командира в памяти/файле; торговля между системами
  работает в рамках одного запуска.
- Имена систем есть в ядре (T05), но CLI показывает номер, а не имя.
- Нет полёта, станции, боя, рендеринга, звука, карт.

## Заглушки

- `elite_tools` — `dump-galaxy0`; без подкоманды exit 2.
- `elite_app --play` — только станционное меню: рынок, статус, прыжок, файлы.

## История REWORK

- Qwen сначала не записал файлы, затем выдал T01-версию с `system_seeds` =
  номер твиста и `dump-galaxy0`, печатавшим твисты вместо систем. REWORK
  исправил на `4 * index` и проверил первые строки дампа.
- T02 выполнен ведущим; фикстура и тесты независимы от кода.
- T05 (29.11): исполнитель `qwen/swift-iq3_xxs` упёрся в лимит контекста и
  затёр `names_fixtures.rs` до трёх строк. Файл восстановлен из git, три
  правки (таблица `QQ16` на 32 токена, цикл 8 прыжков, `rotate_left` вместо
  ручного ROL из-за `clippy::manual_rotate`) внесены ведущим по REWORK-списку
  и перепроверены приёмкой.
- T05: тесты `save_load` писали в системный `%TEMP%`, который в песочнице DSH
  запрещён для записи (`os error 5`) — переведены на `CARGO_TARGET_TMPDIR`
  (каталог `target/tmp`); демо-сценарий при недоступном `%TEMP%` пишет сейв
  в текущий каталог.

## Блокеры

- `git` CLI нет в PATH; используется портативный MinGit
  (`_setup\mingit\cmd\git.exe`). История:
  https://github.com/3586090-afk/Elite, ветка `main`.
- Полной дифференциальной сверки с собранным оригиналом нет: `beebasm`/
  эмулятор не проверены. Эталон — независимая Python-модель 6502-инструкций.
- `docs/source_map.json` не публикуется (индекс комментариев эталона).

## Следующая конкретная задача

**T06 ACCEPT (29.11.2026)**: `docs/tasks/T06_VERIFY.ps1` — 16/16 exit 0,
`cargo test --workspace` — 102 теста, 0 failed; `cargo fmt --check` и
`clippy -D warnings` — exit 0.

- T06-A: точные данные Viper, `face_centroid`, независимая фикстура (9 сцен).
- T06-B: `project_ship`, `normalise_point`, `tdiv`, `scene_pose`, матрицы —
  в `crates/elite_core/src/ships.rs`; 12 тестов сверяют сцены с фикстурой.
- T06-C: `crates/elite_app/src/render.rs`, тесты `render_scenes.rs`,
  `elite_app --scene <name>`.
- **Следующая задача — T07** (`docs/tasks/T07_flight.md`, REVISION 1): углы
  alpha/beta, поворот ориентации (MVS4), нормализация (NORM), скорость и
  движение вперёд (MVEIT), демо `elite_app --flight`; приёмка
  `docs/tasks/T07_VERIFY.ps1` и независимая фикстура `flight_expected.rs`.
  Исполнитель — Qwen coder (Strata), см. `docs/ORCHESTRATION.md`.
