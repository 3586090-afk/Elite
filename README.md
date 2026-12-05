# Elite → Rust: ядро, рынок, командир (T01–T03)

Порт детерминированной игровой логики Elite на Rust. Сейчас готовы числовое
ядро (RNG, целочисленная математика, генерация систем галактики 0), рынок
(цены, наличие, трюм, деньги, покупка/продажа) и состояние командира с
собственным форматом сохранения. Окон, звука и ввода-вывода пока нет.

## Источник истины

Эталонный репозиторий (только чтение, ничего в нём менять нельзя):

```
C:\Users\Darlock\Desktop\Elit NEW\elite-source-code-library-main
```

Это библиотека исходного кода Elite (Mark Moxon, 6502). Реализация сверяется с
инструкциями из `library/common/main/subroutine/` (`dornd.asm`, `multu.asm`,
`mu11.asm`, `squa2.asm`, `ll5.asm`, `tt54.asm`, `tt20.asm`, `tt24.asm`) и с
переменными из `library/common/main/variable/` (`rand.asm`,
`na_per_cent-na2_per_cent.asm`).

Эталонные числа для тестов лежат в `docs/tests/galaxy0_and_rng_expected.json` и
в машинно-читаемом виде в `crates/elite_core/tests/data/galaxy0_expected.rs`.
Они получены **независимой** Python-моделью тех же 6502-инструкций, поэтому
тесты — настоящая проверка, а не тавтология. Значения менять нельзя.

## Правила кода

* Только `std`: крейтов из crates.io нет и быть не должно (реестр недоступен).
* В `crates/elite_core/src` нет арифметики с плавающей точкой — только целые
  числа с явным переполнением (`wrapping_add`, `wrapping_mul`, маски `& 0xFF`,
  `& 0xFFFF`), как на 6502.
* `unsafe_code = "deny"` включён на уровне workspace (`Cargo.toml`).

## Сборка и запуск

Все команды — из корня проекта, в PowerShell:

```powershell
cargo test --workspace                                    # тесты ядра
cargo run -p elite_app                                    # отчёт ядра (Lave, DORND)
cargo run -p elite_app -- --voice                         # голосовой режим (T08)
cargo run -p elite_app -- --station [name]  # отчёт сцены станции Coriolis (T09-A)
cargo run -p elite_app -- --dock [scenario]# сценарии стыковки (T09-B)
cargo run -p elite_app -- --dock-test         # сценарные блоки через API игры (T09-C)
cargo run -p elite_tools -- dump-galaxy0                  # дамп 256 систем
cargo run -p elite_tools                                    # подсказка, код возврата 2
```

Проверки качества:

```powershell
cargo fmt --check
cargo check --all-targets
cargo clippy --all-targets --all-features -- -D warnings
powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T01_VERIFY.ps1"
```

Голосовое управление (T08): `cargo run -p elite_app -- --voice` поднимает TCP
`127.0.0.1:47890`; мост `docs/tasks/voice_bridge.py` (Vosk ru small, модель в
`..\_setup\voice\models\vosk-model-small-ru-0.22`, запускать
`..\_setup\voice\venv\Scripts\python.exe`) шлёт команды `dock/ecm/missile/fire/repair`,
`jump N`, `buy I Q`, `save elite.sav`. Проверка моста без микрофона:
`python docs\tasks\voice_bridge.py --dry-run < docs\tasks\T08_phrases.txt`.

Станция (T09-A): `cargo run -p elite_app -- --station` печатает отчёты станции
Coriolis во всех 9 детерминированных сценах и строку `STATUS: t09-station-ok`;
`--station <name>` — только выбранную сцену (строка вида
`station <name>: visible|hidden(<reason>), faces <indices|none>, edges N/28`).
Неизвестная сцена — сообщение в stderr и код возврата 2.

Стыковка (T09-B/T09-C): `cargo run -p elite_app -- --dock [scenario]` печатает по
одной строке на сценарий вида `dock <name>: <результат> (<причина>)`. Порядок проверок:
гейт близости, затем hostile → угол носа → курс/конус → угол паза; результат —
`docked`, `MinorDamage{...}` или `Death`. Прогон завершается строкой
`STATUS: t09b-dock-ok`; неизвестный сценарий — сообщение в stderr и exit 2.

`cargo run -p elite_app -- --dock-test` дополнительно прогоняет три блока через
публичный API игры (`aimed:`/`no-station:`/`hostile:`, 10 теговых строк) и печатает
`STATUS: t09c-dock-ok`.

Полёт к станции, вылет, вращение станции и интерактивный докинг-экран ещё не
реализованы — это следующий этап. Проверки стыковки: `cargo test -p elite_core --test
docking_math` (17 тестов) и `docs/tasks/T09B_VERIFY.ps1` (включая регрессии T01–T09-A).

## Что делает приложение

`cargo run -p elite_app` печатает:

* номер системы Lave, найденный перебором 256 систем по координатам (20, 173);
* её данные: economy, government, tech level (на экране = `tech_level + 1`),
  население (в единицах 0.1 млрд) и производительность;
* первые 8 чисел `DORND` из эталонного сида `[0x49, 0x53, 0x78, 0x6C]`;
* строку `STATUS: core-online`.

`cargo run -p elite_tools -- dump-galaxy0` печатает 256 строк:

```
index x y economy government tech population productivity
```

`index` — игровой номер системы 0..255; один шаг нумерации равен четырём
твистам сидов (`tt20.asm:17-28`). Сырой доступ к последовательности твистов
(для сверки со старой фикстурой) — `Seeds::twisted_times(n)`; это не номер
системы.

## Структура

```
Cargo.toml                              # workspace: members, resolver 2, lints
crates/elite_core/                      # ядро: math, rng, universe, market (только std)
crates/elite_core/tests/                # тесты против независимых фикстур
crates/elite_core/tests/data/galaxy0_expected.rs          # 256 TT54-твистов (не систем)
crates/elite_core/tests/data/galaxy0_systems_expected.rs # 256 систем по номеру системы
crates/elite_core/tests/data/market_expected.rs          # QQ23 + 11 случаев цен/наличия
crates/elite_core/src/commander.rs      # Commander: поля NA%, jameson()
crates/elite_core/src/save.rs           # свой формат v1: ELRS + FNV-1a
crates/elite_core/src/docking.rs        # проверка стыковки (T09-B, только std)
crates/elite_core/tests/docking_math.rs # 17 тестов границ порогов и гейта
crates/elite_app/src/dock_demo.rs       # сценарии --dock (11 строк + STATUS)
crates/elite_app/src/dock_test.rs       # блоки сценариев --dock-test (T09-C)
crates/elite_app/tests/dock_integration.rs # 7 интеграционных тестов стыковки
crates/elite_app/                       # консольный отчёт ядра
crates/elite_tools/src/lib.rs           # формат строки дампа: dump_line / dump_galaxy0
crates/elite_tools/src/main.rs          # CLI dump-galaxy0
crates/elite_tools/tests/dump_galaxy0.rs# проверка 256 строк дампа
docs/tasks/T01_numeric_core.md          # спека T01
docs/tasks/T02_market.md                # спека T02
docs/tasks/T03_commander_save.md        # спека T03
docs/tests/galaxy0_and_rng_expected.json# эталонные значения для чтения человеком
docs/tests/market_expected.json         # рыночные эталонные значения
```

`Seeds::system_seeds(n)` — единственная публичная функция номера системы:
`n` — игровой номер 0..255, применяется `4 * n` твистов. Lave — система 7
галактики 0 = 28-й твист (`library/enhanced/main/variable/rupla.asm:70`:
`System 7, Galaxy 0`).

## Рынок (T02)

`elite_core::market` содержит `QQ23` (17 товаров), `TT151`/`GVL`/`var`/`TNPR`,
`CargoHold` (20/35 т, лимит 200 для kg/g/alien) и `Wallet` в десятых кредита.
Это только ядро: экранов рынка ещё нет. Проверки — `cargo test --workspace`
(168 тестов) и `docs/tasks/T02_VERIFY.ps1`.

## Командир и сохранение (T03)

`elite_core::commander` содержит `Commander` (JAMESON, Lave, CASH, fuel,
cargo, lasers, equipment, FIST/TALLY/SVC). `elite_core::save` — собственный
формат v1 (`ELRS`, version, payload, FNV-1a), с валидацией и отказами на
битом входе. Это не оригинальный `NA%`; совместимость не заявляется.

## Статус этапа

T01 — каркас workspace и числовое ядро. T02 — рынок-ядро. T03 — командир и
свой save. Готово:

* `DORND` / `DORND2`, `MULTU` / `SQUA2`, `SQRT(R Q)`;
* твисты сидов (`TT54`), координаты, экономика, правительство, tech level,
  население и производительность (`TT24`);
* галактика 0: 256 систем, якорь Lave (economy 5, government 3, tech level 5,
  население 25 → 2.5 млрд, производительность 7000);
* рынок: цены, наличие, покупка/продажа, трюм, деньги;
* командир и сохранение своего формата;
* станция Coriolis (T09-A), стыковка ядра и CLI `--dock`/`--dock-test` (T09-B/T09-C);
* полёт, голосовые команды, вертикальный срез T04–T06 — см. `docs/STATUS.md`.

Дальше: интеграция стыковки в игровой цикл (`commands::dock` → `Game::try_dock`,
запрет jump/огня в `DOCKED`, вылет `launch`), затем T10 — бой по `docs/ROADMAP.md`.

## Версии

Git 2.56.1 установлен в `D:\Git` и доступен из PATH (`git --version`).

Репозиторий: https://github.com/3586090-afk/Elite, ветка `main`.
`target/` и `docs/source_map.json` не коммитятся: первое — сборка, второе —
индекс эталонных комментариев (условия использования эталона это запрещают).
