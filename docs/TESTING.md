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

## Результат T01 (2026-11-28)

- `cargo fmt --check` — exit 0.
- `cargo check --all-targets` — exit 0.
- `cargo test --workspace` — 12 passed, 0 failed.
- `cargo clippy --all-targets --all-features -- -D warnings` — exit 0.
- `T01_VERIFY.ps1` — все 9 шагов exit 0, `T01 ACCEPT`.
- `elite_app` — `Lave: system 7`, economy 5, government 3, tech 5, pop 25,
  productivity 7000, `STATUS: core-online`.
- `elite_tools dump-galaxy0` — 256 строк.

## Происхождение фикстур

| Файл | Содержимое | Происхождение |
|---|---|---|
| `tests/data/galaxy0_expected.rs` | 24 DORND, 14 LL5, 7 MULTU, 4 twist, 256 TT54-шагов | независимая Python-модель 6502-последовательностей |
| `tests/data/galaxy0_systems_expected.rs` | 256 настоящих систем (4 twist/система) | та же модель, но с шагом `TT20` |
| `docs/tests/galaxy0_and_rng_expected.json` | человекочитаемая копия старых данных | предыдущая итерация |

**Важно:** фикстуры не генерируются кодом под тестом. Они получены отдельной
моделью инструкций, поэтому тест — проверка совпадения, а не тавтология.

## Что тесты не доказывают

- Они не доказывают побитовую идентичность всей игры.
- Нет запуска оригинального 6502-кода/эмулятора.
- Нет сравнения с эталонным изображением или звуком.
- Нет тестов полёта/станции/боя, потому что этих подсистем ещё нет.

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