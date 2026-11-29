# TESTING

## Как запускать

Рабочая директория: `C:\Users\Darlock\Desktop\Elit NEW\elite-rust`.

```powershell
cargo fmt --check
cargo check --all-targets
cargo test --workspace
cargo clippy --all-targets --all-features -- -D warnings
cargo run -p elite_app
cargo run -p elite_tools -- dump-galaxy0
```

Приёмка T01:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T01_VERIFY.ps1"
```

**Замечание об окружении:** в системе есть Windows PowerShell 5.1
(`powershell.exe`), но нет `pwsh`. Поэтому скрипт запускается через
`powershell -File`, а не `pwsh -File`. Это не ошибка проекта.

**Замечание о песочнице DSH (2026-11-29):** в DSH-песочнице бинарник,
запущенный из workspace, не может писать в системный `%TEMP%`
(`os error 5. Отказано в доступе`), хотя обычный процесс может. Поэтому
тесты, которым нужен файл, используют `CARGO_TARGET_TMPDIR` (`target/tmp`),
а демо-сценарий при недоступном `%TEMP%` пишет сейв в текущий каталог.
Если запускать тесты в обычном терминале, всё работает и с `%TEMP%`.

## Результат T01 (2026-11-28)

- `cargo fmt --check` — exit 0.
- `cargo check --all-targets` — exit 0.
- `cargo test --workspace` — 12 passed, 0 failed.
- `cargo clippy --all-targets --all-features -- -D warnings` — exit 0.
- `T01_VERIFY.ps1` — все 9 шагов exit 0, `T01 ACCEPT`.
- `elite_app` — `Lave: system 7`, economy 5, government 3, tech 5, pop 25,
  productivity 7000, `STATUS: core-online`.
- `elite_tools dump-galaxy0` — 256 строк.

## Результат T03 (2026-11-28)

- `cargo fmt --check`, `cargo check --all-targets`,
  `cargo clippy --all-targets --all-features -- -D warnings` — exit 0.
- `cargo test --workspace` — **39 passed, 0 failed**:
  12 numeric + 13 market + 13 commander/save + 1 dump_galaxy0.
- `T03_VERIFY.ps1` — 8/8 exit 0, `T03 ACCEPT`.
- `cargo test -p elite_core --test commander_save` — 13 passed.
- Проверены defaults JAMESON, round-trip, детерминизм, 6 классов ошибок,
  битый checksum/magic/version/длина, cargo 20/35 и лимит 200.
- Запись в файл и атомарность — T04, не T03.

## Результат T02 (2026-11-28)

- `cargo fmt --check`, `cargo check --all-targets`,
  `cargo clippy --all-targets --all-features -- -D warnings` — exit 0.
- `cargo test --workspace` — **26 passed, 0 failed**:
  12 numeric + 13 market + 1 dump_galaxy0.
- `T02_VERIFY.ps1` — все 9 шагов exit 0, `T02 ACCEPT`.
- `cargo test -p elite_core --test market_fixtures` — 13 passed.
- Рынок проверен на 11 случаях economy/QQ26 (все 17 товаров), плюс покупка,
  продажа, отказы, TNPR-границы, 16-битное переполнение GCASH.

## Происхождение фикстур

| Файл | Содержимое | Происхождение |
|---|---|---|
| `tests/data/galaxy0_expected.rs` | 24 DORND, 14 LL5, 7 MULTU, 4 twist, 256 TT54-шагов | независимая Python-модель 6502-последовательностей |
| `tests/data/galaxy0_systems_expected.rs` | 256 настоящих систем (4 twist/система) | та же модель, но с шагом `TT20` |
| `tests/data/market_expected.rs` | таблица QQ23 + 11 случаев цен/наличия | независимая Python-модель `TT151`/`GVL`/`var` |
| `docs/tests/galaxy0_and_rng_expected.json` | человекочитаемая копия старых данных | предыдущая итерация |
| `docs/tests/market_expected.json` | человекочитаемая копия рыночных данных | та же Python-модель |

**Важно:** фикстуры не генерируются кодом под тестом. Они получены отдельной
моделью инструкций, поэтому тест — проверка совпадения, а не тавтология.

## Что тесты не доказывают

- Они не доказывают побитовую идентичность всей игры.
- Нет запуска оригинального 6502-кода/эмулятора.
- Нет сравнения с эталонным изображением или звуком.
- Нет тестов полёта/станции/боя, потому что этих подсистем ещё нет.
- Рынок проверен как ядро; экраны `TT167`/`TT213`/`TT219` не тестировались.
- Save проверен как кодек; файловая запись/атомарность не тестировались.

## Уровни проверки по заданию

1. Модульные тесты арифметики — да.
2. Фиксированные векторы — да.
3. Тесты алгоритмов — да.
4. Инварианты — да.
5. Сквозные сценарии — только консольный отчёт.
6. Визуальные сравнения — нет.
7. Дифференциальные проверки с оригиналом — нет.

## Исполнитель и приёмка

Субагент `qwen/swift-iq3_xxs` сначала остановился без вывода, затем завершился
и записал свою версию T01. Его результат прошёл `T01_VERIFY.ps1` по exit code,
но ведущий нашёл смысловую ошибку: `dump-galaxy0` печатал строки твистов, а не
системы (система 1 — `183 2` вместо `152 205`), а `system_seeds` сохраняла
трактовку «номер твиста». После REWORK:

- `system_seeds(n)` = игровой номер, `4 * n` твистов;
- `twisted_times(n)` — только сырые твисты/старая фикстура;
- `dump-galaxy0` печатает системы;
- `T01_VERIFY.ps1` проверяет первые две строки дампа, а не только количество.

Вывод: приёмка по `exit code` недостаточна; нужна проверка смысла данных.