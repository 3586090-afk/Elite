# ARCHITECTURE_RUST

## Workspace

```
elite-rust/
  Cargo.toml                 # workspace, resolver 2, unsafe_code = deny
  crates/
    elite_core/              # детерминированная логика, без окна/звука
      src/lib.rs
      src/math.rs            # MULTU, SQUA2, LL5
      src/rng.rs             # DORND / DORND2
      src/universe.rs        # TT54/TT20/TT24, сиды, координаты
      src/market.rs          # QQ23/TT151/GVL/var/TNPR, CargoHold, Wallet
      src/commander.rs       # NA%: CASH, fuel, cargo, lasers, equipment
      src/save.rs            # свой формат v1: ELRS + FNV-1a
      tests/numeric_fixtures.rs
      tests/market_fixtures.rs
      tests/commander_save.rs
      tests/data/*.rs        # независимые фикстуры
    elite_app/               # консольная точка входа T01
    elite_tools/             # dump-galaxy0 (lib + bin + test)
  docs/
  assets/                    # пока пусто/не создавался
```

## Границы

- `elite_core` не зависит от `elite_app`, окна, звука, файловой системы.
- `elite_app` — единственное место, где позже появятся окно и ввод.
- `elite_tools` не участвует в игровом цикле.

## Числовая модель

- В ядре нет `f32`/`f64`; все операции целочисленные.
- Переполнение 8/16 бит задаётся `wrapping_*` и масками.
- `usize` используется только для индексов/итераторов, не для игровой
  арифметики.
- Константы галактики — из `tt24`/`na_per_cent`, не «по памяти».

## Данные

- `Seeds` — три `u16`, соответствует `QQ15`.
- `SystemData` — вычисляемые поля, не хранимая структура 6502.
- `Rng` — приватный `[u8;4]`, доступ к состоянию только через `state()`.

## Следующие слои (план)

1. `market` — **готово** (T02).
2. `commander`/`save` — **готово** (T03); свой формат, не оригинальный `NA%`.
3. `app` — вертикальный срез (T04): рынок, прыжок, save/load.
4. `render` — проекция и каркасы (в `elite_app`, не в ядре).
5. `station`/`combat`/`ai` — после подтверждения правил по исходникам.

## Проверяемость

Каждый модуль должен иметь:
- фикстуры с независимым происхождением;
- тесты границ/переполнений;
- отсутствие плавающей точки в игровой логике;
- doc-комментарий с путём и меткой эталона.