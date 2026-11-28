# Elite → Rust: числовое ядро (этап T01)

Порт детерминированной игровой логики Elite на Rust. На этом этапе — только
числовое ядро: генератор случайных чисел, целочисленная математика и генерация
систем галактики 0. Никаких окон, звука и ввода-вывода.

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
crates/elite_core/                      # ядро: math, rng, universe (только std)
crates/elite_core/tests/                # тесты против независимых фикстур
crates/elite_core/tests/data/galaxy0_expected.rs          # 256 TT54-твистов (не систем)
crates/elite_core/tests/data/galaxy0_systems_expected.rs # 256 систем по номеру системы
crates/elite_app/                       # консольный отчёт ядра
crates/elite_tools/                     # утилита dump-galaxy0
docs/tasks/T01_numeric_core.md          # спека этапа
docs/tests/galaxy0_and_rng_expected.json# эталонные значения для чтения человеком
```

`Seeds::system_seeds(n)` — единственная публичная функция номера системы:
`n` — игровой номер 0..255, применяется `4 * n` твистов. Lave — система 7
галактики 0 = 28-й твист (`library/enhanced/main/variable/rupla.asm:70`:
`System 7, Galaxy 0`).

## Статус этапа

Этап T01 — каркас workspace и числовое ядро. Готово:

* `DORND` / `DORND2`, `MULTU` / `SQUA2`, `SQRT(R Q)`;
* твисты сидов (`TT54`), координаты, экономика, правительство, tech level,
  население и производительность (`TT24`);
* галактика 0: 256 систем, якорь Lave (economy 5, government 3, tech level 5,
  население 25 → 2.5 млрд, производительность 7000).

Дальше по плану: графика/окно, корабль и физика, торговля и бой — поверх этого
же ядра.

## Версии

`git` не добавлен в PATH, но локально используется портативный MinGit:

```
C:\Users\Darlock\Desktop\Elit NEW\_setup\mingit\cmd\git.exe
```

Репозиторий: https://github.com/3586090-afk/Elite, ветка `main`.
`target/` и `docs/source_map.json` не коммитятся: первое — сборка, второе —
индекс эталонных комментариев (условия использования эталона это запрещают).
