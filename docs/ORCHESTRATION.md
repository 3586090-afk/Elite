# Оркестрация: DeepSeek — лид, Qwen — исполнитель

## Роли

| Роль | Модель | Что делает | Что НЕ делает |
|---|---|---|---|
| **Лид / проверяющий** | `aitunnel/deepseek-v4.1-flash-1017` | читает эталонный ассемблер, пишет спеки и приёмочные скрипты, независимо вычисляет эталонные значения, запускает проверки, читает diff, выносит ACCEPT/REWORK | не переписывает код за исполнителем без пометки REWORK |
| **Исполнитель** | `qwen/swift-iq3_xxs` | пишет код строго по спеке в `docs/tasks/T##_*.md`, гоняет `cargo`, приводит реальный вывод | не меняет эталон, не меняет эталонные фикстуры, не расширяет объём задачи |
| **Исполнитель (основной на T06)** | `unsloth/peculiar-ragdoll/Tiel-Coder-35B-A3B-GGUF` | то же, но с большим контекстом; подключается после рестарта DSH (см. «Передача после рестарта») | то же |

## Цикл

1. Лид кладёт спеку `docs/tasks/T##_<тема>.md` + приёмку `docs/tasks/T##_VERIFY.ps1` + (если нужно) независимые эталонные данные.
2. Исполнитель выполняет спеку, отвечает: файлы, реальный вывод команд, что не вышло.
3. Лид запускает `T##_VERIFY.ps1`, читает код, проверяет на подмену смысла (например, `as f64` вместо целочисленной арифметики).
4. Лид выносит ACCEPT (обновляет `docs/STATUS.md`) или REWORK-список замечаний → шаг 2.

Правило: **ожидаемые значения никогда не берутся из кода под тестом.**
Эталон T01 получен независимой Python-моделью 6502-инструкций.

## Маршрутизация субагента (фактическая проверка)

- После смены политики `list_subagent_models` показывает `qwen` и
  `aitunnel`; модель `qwen/swift-iq3_xxs` доступна.
- Субагент `qwen-t01` сначала остановился до завершения, не создав файлов.
  Позже он завершился и записал собственную версию T01 (11 тестов, файлы
  `crates/...`).
- Проверка ведущего: exit code приёмки был 0, но `elite_tools dump-galaxy0`
  печатал строки твистов, а не системы (система 1 = `183 2` вместо `152 205`),
  а `system_seeds` сохраняла трактовку «номер твиста». Это семантическая
  ошибка, которую счётчик строк не ловил.
- REWORK ведущего: единая `system_seeds(n)` = `4 * n` твистов; `twisted_times`
  только для сырых твистов; инструмент исправлен; приёмка теперь проверяет
  первые две строки дампа. После REWORK — `T01 ACCEPT`.
- Вывод: Qwen можно использовать как исполнителя, но результат обязательно
  проверять по смыслу, а не только по exit code.

## Доска задач

| ID | Тема | Спека | Статус | Проверка |
|---|---|---|---|---|
| T01 | Каркас workspace + числовое ядро (RNG, MULTU/SQUA2/LL5, TT54/TT20/TT24) | `docs/tasks/T01_numeric_core.md` | **ACCEPT 28.11.2026** (`T01_VERIFY.ps1`: 9/9 exit 0) | `docs/tasks/T01_VERIFY.ps1` |
| T02 | Рынок: `QQ23`, `QQ26`, `TT151`/`GVL`/`var`/`tnpr`, покупка/продажа | `docs/tasks/T02_market.md` | **ACCEPT 28.11.2026** (`T02_VERIFY.ps1`: 9/9 exit 0) | `docs/tasks/T02_VERIFY.ps1` |
| T03 | Сохранение/загрузка (свой формат + версия + устойчивость к порче) | `docs/tasks/T03_commander_save.md` | **ACCEPT 28.11.2026** (`T03_VERIFY.ps1`: 8/8 exit 0) | `docs/tasks/T03_VERIFY.ps1` |
| T04 | Вертикальный срез: старт, состояние командира, экран рынка, прыжок, сохранение | `docs/tasks/T04_vertical_slice.md` | **ACCEPT 29.11.2026** (`T04_VERIFY.ps1`: 13/13 exit 0) | `docs/tasks/T04_VERIFY.ps1` |
| T05 | Имена систем (`cpl`/`QQ16`) и galactic hyperdrive (`ghy`) | `docs/tasks/T05_names_galactic.md` | **ACCEPT 29.11.2026** (`T05_VERIFY.ps1`: 10/10 exit 0) | `docs/tasks/T05_VERIFY.ps1` |
| T06 | Геометрия кораблей и проекция одного объекта | `docs/tasks/T06_geometry.md` (REVISION 2) | **ACCEPT 29.11.2026** (`T06_VERIFY.ps1`: 16/16 exit 0) | `docs/tasks/T06_VERIFY.ps1` |
| T07 | Полёт: углы alpha/beta, поворот (MVS4), нормализация (NORM), скорость и движение (MVEIT) | `docs/tasks/T07_flight.md` (REVISION 1) | **ACCEPT 29.11.2026** (`T07_VERIFY.ps1`: 14/14 exit 0) | `docs/tasks/T07_VERIFY.ps1` |
| T08 | Голосовое управление: микрофон/Vosk -> TCP -> `elite_app --voice` | `docs/tasks/T08_voice.md` (REVISION 2) | **ACCEPT 29.11.2026** (`T08_VERIFY.ps1`: 15/15 exit 0) | `docs/tasks/T08_VERIFY.ps1` |
| T09 | Станция Coriolis: blueprint и проекция (этап A) | `docs/tasks/T09_station.md` (REVISION 1) | **ACCEPT 29.11.2026** (`T09_VERIFY.ps1`: 15/15 exit 0) | `docs/tasks/T09_VERIFY.ps1` |

## Готово к работе (сделал лид)

- `docs/tests/galaxy0_and_rng_expected.json` — старый эталон: 256
  последовательных TT54-шагов, DORND (24 шага), twist, sqrt, умножение.
- `crates/elite_core/tests/data/galaxy0_expected.rs` — те же данные в Rust.
- `crates/elite_core/tests/data/galaxy0_systems_expected.rs` — **новый**
  корректный эталон: 256 систем по четыре twist, Lave = 7.
- Корневой `Cargo.toml` (workspace, `unsafe_code = "deny"`).
- Спека T01 (REVISION 2) и приёмочный скрипт.
- После REWORK: 12 тестов, `system_seeds` с игровым номером, корректный
  `dump-galaxy0`, проверка первых строк дампа в `T01_VERIFY.ps1`.
- T02: `crates/elite_core/src/market.rs`, 13 тестов, независимая фикстура
  `market_expected.rs` (11 случаев economy/QQ26), `T02_VERIFY.ps1`.
- Всего `cargo test --workspace`: 39 тестов.
- T03: `commander.rs`, `save.rs`, 13 тестов, формат `ELRS` v1; `T03_VERIFY.ps1`.

## Якорь подлинности

Галактика 0, система **7** = **Lave**: координаты (20, 173), сиды
`0xAD38/0x149C/0x151D`, economy 5, government 3, tech_level 4 (на экране 5),
population 25 (= 2.5 млрд), productivity 7000.

Ранее здесь было написано «система 28» — это ошибка: 28 — число TT54-twist
от стартовых сидов, а не номер системы. Независимое подтверждение: `cpl` +
`QQ16` дают имя `LAVE` для этих сидов; `TT20` делает 4 twist на систему.
Расхождение хотя бы в одном поле по-прежнему означает ошибку в порте
TT54/TT24 либо в чтении ассемблера.

## Передача после рестарта (T06, 29.11.2026)

### Что уже сделано и проверено

- **T06-A DONE**: `crates/elite_core/src/ships.rs` — данные Viper 15/20/7 из
  `ship_viper.asm:75-127`, `face_centroid`; `crates/elite_core/tests/ship_geometry.rs`
  — 6 тестов (размеры, точные таблицы, индексы, нормали наружу, уникальность рёбер).
- Спека T06 переписана: `docs/tasks/T06_geometry.md` (REVISION 2, пайплайн §4,
  сцены §4.6, API §5, DEVIATION §8). WIP `..\_parked\t06-wip` отвергнут (§0.1).
- Независимая Python-модель `docs/tasks/T06_gen_projection.py` и сгенерированная
  ею фикстура `crates/elite_core/tests/data/viper_projection_expected.rs`
  (9 сцен: front/rear/near/side/outside_fov_x/far/behind/yaw_45/pitch_minus_45).
- Приёмка `docs/tasks/T06_VERIFY.ps1`: файлы, отсутствие float/unsafe/крейтов,
  `fmt`/`check`/`clippy`, тесты, независимая сверка фикстуры (`--check`),
  смысловые проверки `--scene front|rear|far`, регрессии T04 и T05.
- `cargo test --workspace` = **89 тестов, 0 failed**; `cargo fmt --check` и
  `clippy -D warnings` — exit 0.
- T06_VERIFY пока НЕ зелёный (ожидаемо): нет `render.rs`/`render_scenes.rs`,
  в `ship_geometry` 6 тестов < 12.

### Маршрут исполнителя после отказа от Tiel (29.11.2026)

- Tiel (unsloth, `llama-server`) снят с задач: после перезапуска DSH
  `llama-server.exe` не работает (бывший порт 57420 не слушается), Unsloth
  Studio закрыт. Попытка вести двух исполнителей не удалась; остаёмся на одном.
- Единственный исполнитель — **Qwen coder** в Strata. Движок `strata.exe` держит
  pack `C:\MODEl_LLM\packs\coder-iq1_m` (Qwen3.8-Flash-Next coder, контекст
  393216) и отдаёт OpenAI-совместимый API на `http://127.0.0.1:18500/v1`.
  Ключ — поле `api_key` из `C:\Users\Darlock\.strata\data\native-instances\6f238c11-cd72-47d2-b3f6-20eeadfe182f.json`
  (64 символа; при перезапуске Strata инстанс и ключ меняются).
- Профиль `C:\Users\Darlock\.dsh\profiles\desktop\cordis.patch.yml`: у провайдера
  `qwen` теперь `baseURL: http://127.0.0.1:18500/v1`. id модели в
  `allowedModels` оставлен `swift-iq3_xxs`, но Strata принимает любое имя модели
  и реально отвечает моделью `coder-iq1_m`; отдельного id в DSH не требуется.
- Ключ `QWEN_API_KEY` в `C:\Users\Darlock\.dsh\.credentials.yaml` заменён на
  текущий Strata `api_key`. Проверено: `/v1/models` и `/v1/chat/completions` → 200
  на 18500 (ключ из инстанс-файла, без ключа — 401).
- Проверка маршрута из DSH: субагент `qwen-probe` прочитал `docs/STATUS.md` и
  выдал 3 факта; значит вызовы через DSH работают с этой конфигурацией.
- Приёмки T06 всё это не меняет: T06-B/T06-C те же, исполнитель — Qwen coder.
- Держим в уме: `allowedModels` сэмплируется при старте сессии, поэтому новый
  чат может потребоваться только если менять список моделей; смена `baseURL`
  подхватывается без рестарта DSH (проверено тест-спавном).

### Маршрут исполнителя на T08 (29.11.2026, факт)

- Провайдер `strata` (`unsloth-ud-q4_k_xl`, `192.168.0.124:47832`) в этой сессии
  оказался непригоден для записи кода: субагент `qwen-t08` за ~30 минут не создал
  ни одного файла (в ответах — искажённые кириллица/идентификаторы, попытки
  несуществующих команд `Set-File`).
- Работа выполнена моделью `unsloth/Qwen3-Coder-30B-A3B-Instruct-GGUF`
  (`192.168.0.100:8888`), но её контекст ~68k исчерпывается за 2-4 шага, поэтому
  задача резалась на микро-задания: один агент = 1-2 файла + обязательная проверка
  (`cargo check`/`cargo test`, dry-run моста, синтаксис PS 5.1). Все результаты
  проверялись лидом заново, не по отчёту.
- Итог T08: `T08_VERIFY.ps1` 15/15 exit 0 (включая TCP dock -> DOCKED и регрессии
  T05/T06/T07); `cargo test --workspace` — 123 теста, 0 failed.

### Следующие шаги (T07 и T08 закрыты)

1. **T06-A/B/C — DONE, `T06_VERIFY.ps1` 16/16 exit 0, T06 ACCEPT 29.11.2026**
   (см. `docs/STATUS.md`; коммиты `022dd13`, `fb6d1bf`, `3dcc787`).
2. **T07 — DONE/ACCEPT 29.11.2026**: `T07_VERIFY.ps1` 14/14 exit 0; спека
   `docs/tasks/T07_flight.md`, независимая модель `docs/tasks/T07_gen_flight.py`,
   фикстура `crates/elite_core/tests/data/flight_expected.rs`. Исполнитель —
   Qwen coder (Strata).
3. **T08 — DONE/ACCEPT 29.11.2026**: `T08_VERIFY.ps1` 15/15 exit 0 (голосовое
   управление, TCP-мост, регрессии T05/T06/T07); `cargo test --workspace` —
   123 теста, 0 failed (см. «Маршрут исполнителя на T08»).
4. **T09-A — DONE/ACCEPT 29.11.2026**: станция Coriolis (blueprint 16/28/14,
   обобщённая проекция `ProjectedShape`/`project_shape`, CLI `--station`,
   независимая фикстура 9 сцен); `T09_VERIFY.ps1` 15/15 exit 0,
   `cargo test --workspace` — 132 теста, 0 failed. Спека
   `docs/tasks/T09_station.md` (REVISION 1).
5. **T09-B — DONE/ACCEPT 29.11.2026**: стыковка ядра `elite_core/src/docking.rs`
   (`check_docking`, гейт близости по осям, пороги конуса/курса/крыши, отказ и
   исход), CLI `elite_app --dock` (11 сценариев + `STATUS: t09b-dock-ok`),
   `Game::try_dock`; `T09B_VERIFY.ps1` 12/12 exit 0; спека
   `docs/tasks/T09B_docking.md`.
6. **T09-C — DONE**: прогонщик трёх сценарных блоков через публичный API игры —
   `crates/elite_app/src/dock_test.rs`, режим `elite_app --dock-test` (блоки
   `aimed:`/`no-station:`/`hostile:`, 10 теговых строк + `STATUS: t09c-dock-ok`),
   интеграционный тест `crates/elite_app/tests/dock_integration.rs` (7 шт.);
   шаг `dock-test` в `T09B_VERIFY.ps1` ACCEPT. `cargo test --workspace` — 168
   тестов, 0 failed.
7. **Следующие шаги:** интеграция стыковки в игровой цикл (`commands::dock` →
   `Game::try_dock`, запрет jump/огня в `DOCKED`, вылет `launch`), затем T10 —
   бой/ИИ/оборудование по `docs/ROADMAP.md`.

### Напоминание исполнителям

- Только точечный `edit`, никогда не перезаписывать существующие файлы.
- Ожидаемые числа — только из фикстуры, не из кода под тестом.
- Песочница: не писать в `%TEMP%`, использовать `CARGO_TARGET_TMPDIR`.
- git CLI в PATH: `git --version` = 2.56.1 (`D:\Git`). Пуш только в
  https://github.com/3586090-afk/Elite, ветка `main`.
- Слово `unsafe` нельзя класть даже в doc-комментарии — приёмка T04/T09B
  сканирует исходники на него.
- Субагенты с малым контекстом: дробить на микро-задания и проверять каждый файл
  тестами/линтом, а не отчётом агента.