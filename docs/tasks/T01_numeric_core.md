# T01 — Каркас workspace + числовое ядро (RNG, математика, генерация систем)

> **REVISION 2 (28.11.2026).** Исправлена семантика номера системы: `TT20`
> делает **четыре** twist на одну систему (`tt20.asm:17-28`), а не один.
> Поэтому `system_seeds(index)` = `4 * index` twist, а Lave — система **7**
> (28 twist), не 28. Старый fixture `galaxy0_expected.rs` содержит
> последовательность TT54 по одному twist на строку; он сохранён как
> проверка twist-последовательности, но не является списком систем.
> Правильный список 256 систем — `galaxy0_systems_expected.rs`.

**Исполнитель:** Qwen (`qwen/swift-iq3_xxs`), работает строго по этой спеке.
**Проверяющий:** DeepSeek (`aitunnel/deepseek-v4.1-flash-1017`) — запускает `docs/tasks/T01_VERIFY.ps1`, читает diff, выносит ACCEPT / REWORK.

Корень проекта: `C:\Users\Darlock\Desktop\Elit NEW\elite-rust`
Эталонный репозиторий (ТОЛЬКО ЧТЕНИЕ, ничего не менять):
`C:\Users\Darlock\Desktop\Elit NEW\elite-source-code-library-main`

---

## 0. Жёсткие правила

1. **Никаких внешних крейтов.** Реестр crates.io недоступен. Только `std`. Не добавлять `serde`, `rand`, `thiserror` и т.п.
2. **Никакой плавающей точки** (`f32`/`f64`) в `crates/elite_core/src/{rng,math,universe}.rs`. Только целочисленная арифметика с явным переполнением (`wrapping_add`, `wrapping_mul`, `& 0xFF`, `& 0xFFFF`).
3. `unsafe` запрещён (в корневом `Cargo.toml` стоит `unsafe_code = "deny"`).
4. Не редактировать существующие файлы: `Cargo.toml` (корень), `docs/source_map.json`, `docs/tests/galaxy0_and_rng_expected.json`, `crates/elite_core/tests/data/galaxy0_expected.rs`.
5. Не придумывать имена меток/файлов эталона. В doc-комментариях указывать только те пути, что даны ниже.
6. Не писать «тесты проходят», если не запускал — приводить реальный вывод.

---

## 1. Что уже есть (не пересоздавать)

```
Cargo.toml                                  # workspace: members, resolver 2, lints
docs/tests/galaxy0_and_rng_expected.json    # эталонные значения (JSON, для чтения человеком)
crates/elite_core/tests/data/galaxy0_expected.rs
    pub const GALAXY0_SYSTEMS: [(u16,u16,u16,u8,u8,u8,u8,u8,u8,u16); 256]
        // ВАЖНО: это 256 последовательных TT54-шагов (один twist на строку),
        // а не 256 систем. Используется для проверки twist-последовательности.
    pub const DORND2_EXPECTED: [(u8,u8,u8); 24]        // (a, x, carry_out)
    pub const SQRT_EXPECTED: [(u8,u8,u8); 14]          // (r, q, sqrt)
    pub const MUL_EXPECTED: [(u8,u8,u8,u8); 7]         // (p, q, high, low)
    pub const TWIST_EXPECTED: [([u16;3],[u16;3]); 4]   // (before, after)
crates/elite_core/tests/data/galaxy0_systems_expected.rs
    pub const GALAXY0_SYSTEMS: [(u16,u16,u16,u8,u8,u8,u8,u8,u8,u16); 256]
        // 256 настоящих систем: по четыре TT54-шага на систему (TT20/TT111).
    pub const LAVE_SYSTEM_INDEX: u8 = 7
```

Эти константы получены **независимо** (Python-модель тех же 6502-инструкций),
поэтому тесты на них — настоящая проверка, а не тавтология. Значения менять нельзя.

---

## 2. Создать файлы

### 2.1 `crates/elite_core/Cargo.toml`

```toml
[package]
name = "elite_core"
version.workspace = true
edition.workspace = true

[lints]
workspace = true

[dependencies]
```

### 2.2 `crates/elite_core/src/lib.rs`

```rust
//! Детерминированное игровое ядро Elite. Без окон, звука и ввода-вывода.
pub mod math;
pub mod rng;
pub mod universe;
```

### 2.3 `crates/elite_core/src/math.rs`

Три процедуры из `library/common/main/subroutine/`:

**`pub fn multu(p: u8, q: u8) -> (u8, u8)`** — `MULTU` (`multu.asm:16-25` + `mu11.asm:20-144`).
Смысл: `(A P) = P * Q` беззнаково. Возврат `(hi, lo)` = `(A, P)`.
Реализация: `let r = (p as u16) * (q as u16); ((r >> 8) as u8, r as u8)`.
В doc-комментарии указать, что это эквивалент shift-and-add из `mu11.asm`.

**`pub fn squa2(a: u8) -> (u8, u8)`** — `SQUA2` (`squa2.asm:16-23`): `(A P) = A * A`. Вернуть `multu(a, a)`.

**`pub fn sqrt_ll5(r: u8, q: u8) -> u8`** — `LL5` (`ll5.asm:17-93`): `Q = SQRT(R Q)`, где `R` — старший байт, `Q` — младший. Результат — целая часть корня, 8 бит.
Реализация без float: `let n = ((r as u32) << 8) | q as u32;` затем целочисленный корень. Разрешён либо собственный restoring-алгоритм (8 итераций, как в эталоне), либо `(n as f64).sqrt()` **запрещено**. Можно: бинарный поиск по `u16`/`u32`, или `integer_sqrt(n)` своей реализацией.

### 2.4 `crates/elite_core/src/rng.rs`

Источник: `library/common/main/subroutine/dornd.asm:32-57`, состояние `RAND..RAND+3` (`library/common/main/variable/rand.asm:1-4`).

```rust
pub const DEFAULT_SEED: [u8; 4] = [0x49, 0x53, 0x78, 0x6C]; // EQUD &6C785349

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rng { /* приватное состояние: [u8;4] */ }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dornd { pub a: u8, pub x: u8, pub carry: bool }
```

Публичный API:
- `pub fn new(seed: [u8; 4]) -> Self`
- `pub fn with_default_seed() -> Self`
- `pub fn state(&self) -> [u8; 4]`
- `pub fn dornd(&mut self) -> Dornd` — одна итерация
- `pub fn dornd2(&mut self) -> Dornd` — то же (входной C не влияет, см. ниже), оставить как отдельное имя для читаемости

Алгоритм (точный порядок, важны промежуточные carry):
```
a  = state[0]
c1 = a >> 7                      // ROL A: C = бит 7
a2 = (a << 1) & 0xFF             // значение после ROL A
x  = a2                          // TAX
s  = a2 + state[2] + c1          // ADC RAND+2
state[0] = s & 0xFF              // STA RAND
state[2] = x                     // STX RAND+2
c2 = s > 0xFF                    // carry из feeder-расчёта
a3 = state[1]                    // LDA RAND+1
x2 = a3                          // TAX
t  = a3 + state[3] + c2          // ADC RAND+3
state[1] = t & 0xFF              // STA RAND+1
state[3] = x2                    // STX RAND+3
carry_out = t > 0xFF
Dornd { a: t & 0xFF, x: x2, carry: carry_out }
```

**Проверенный факт:** входной флаг C не влияет на результат, потому что первая же инструкция `ROL A` его перезаписывает; `DORND2` (`CLC` перед `DORND`) вырожден. Зафиксировать это комментарием в коде; `dornd` и `dornd2` должны давать одинаковые значения.

### 2.5 `crates/elite_core/src/universe.rs`

Источники: `tt54.asm:35-67` (twist), `tt20.asm:17-28` (4 twist = следующий номер системы), `tt24.asm:28-124` (данные системы), `tt23.asm:524-528` + `tt111.asm:93-96` (галактические координаты), `na_per_cent-na2_per_cent.asm:118-123` (Lave и стартовые сиды).

```rust
pub const GALAXY0_SEEDS: Seeds = Seeds { s0: 0x5A4A, s1: 0x0248, s2: 0xB753 };
pub const LAVE_X: u8 = 20;
pub const LAVE_Y: u8 = 173;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Seeds { pub s0: u16, pub s1: u16, pub s2: u16 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemData {
    pub economy: u8,       // 0..7
    pub government: u8,    // 0..7
    pub tech_level: u8,    // 0..14, на экране показывается tech_level + 1
    pub population: u8,    // 1..71 (в единицах 0.1 млрд)
    pub productivity: u16, // 96..62480
}
```

`impl Seeds`:
- `pub fn twist(&mut self)` — один twist:
  `tmp = s0.wrapping_add(s1)` (u16, mod 65536); затем `s0 = s1; s1 = s2; s2 = tmp.wrapping_add(s1)`.
  **Важно:** `tmp` считается ДО перезаписи `s0`/`s1`.
- `pub fn twisted(mut self) -> Seeds`
- `pub fn galactic_x(&self) -> u8` → `(s1 >> 8) as u8`
- `pub fn galactic_y(&self) -> u8` → `(s0 >> 8) as u8`
- `pub fn system_data(&self) -> SystemData`:
  ```
  economy = (s0 >> 8) & 7
  government = (((s1 & 0xFF) >> 3) & 7)
  if government == 0 || government == 1 { economy |= 2 }
  tech = ((economy ^ 7) + (((s1 >> 8) & 3)) + ceil(government / 2)) & 0xFF
      // ceil(g/2) реализуется как LSR с последующим ADC, то есть (g >> 1) + (g & 1)
  population = (tech*4 + economy + government + 1) & 0xFF   // 8-битное переполнение сохраняется
  productivity = ((((economy ^ 7) + 3) * (government + 4) * population) * 8) & 0xFFFF
  ```
  Указать в комментариях, что `tech*4` — это два `ASL A`, а `* 8` — три `ASL/ROL` 16-битной пары, поэтому результат усечён до 16 бит.
- `pub fn system_seeds(index: u8) -> Seeds` — `GALAXY0_SEEDS` после
  `4 * index` твистов. В эталоне `TT20` делает четыре twist на систему
  (`tt20.asm:17-28`), а `TT111` вызывает `TT20` на каждую из 256 систем.
  Система 0 — стартовые сиды (`TT81`); Lave — система 7 (28 twist).

### 2.6 `crates/elite_core/tests/numeric_fixtures.rs`

```rust
#[path = "data/galaxy0_expected.rs"]
mod expected;

#[path = "data/galaxy0_systems_expected.rs"]
mod systems_expected;

use elite_core::{math, rng::Rng, universe::{Seeds, GALAXY0_SEEDS, LAVE_X, LAVE_Y}};
```

Обязательные тесты:
1. `dornd_matches_reference_sequence` — 24 итерации `Rng::with_default_seed().dornd()` против `DORND2_EXPECTED` (проверять `a`, `x`, `carry`).
2. `dornd2_equals_dornd` — последовательности из `dornd` и `dornd2` совпадают.
3. `dornd_zero_state_is_fixed_point` — из `[0,0,0,0]` всегда `(0,0)`.
4. `twist_matches_reference` — `TWIST_EXPECTED`.
5. `galaxy0_all_256_systems` — цикл `Seeds::system_seeds(i)` для `i in 0..=255`, сверка всех 10 полей с `GALAXY0_SYSTEMS` из `galaxy0_systems_expected.rs`.
6. `lave_anchor` — система 7: сиды `(0xAD38, 0x149C, 0x151D)`, координаты `(20, 173)`, `economy 5`, `government 3`, `tech_level 4` (на экране 5), `population 25` (2.5 млрд), `productivity 7000`. Это классические опубликованные данные Lave — независимая проверка.
7. `system_invariants` — по всем 256 системам: `1 <= population <= 71`, `tech_level <= 14`, `economy <= 7`, `government <= 7`, координаты уникальны.
8. `sqrt_matches_reference` + `sqrt_monotone_precision` — на `SQRT_EXPECTED`, плюс свойство `s*s <= n < (s+1)^2`.
9. `mul_matches_reference` — на `MUL_EXPECTED`, плюс `multu(p,q) == squa2` при `p == q`.
10. `legacy_fixture_is_twist_sequence` — 256 последовательных TT54-шагов совпадают с `GALAXY0_SYSTEMS` из старого `galaxy0_expected.rs`; подтверждает, что старый fixture — именно twist-последовательность.

### 2.7 `crates/elite_app`

`Cargo.toml`: пакет `elite_app`, `[lints] workspace = true`, `[dependencies] elite_core = { path = "../elite_core" }`.
`src/main.rs`: без окна (окно — следующий этап). Печатает в stdout отчёт:
- номер системы Lave — 7 (найденный перебором 256 систем по координатам `(20,173)`),
- её `SystemData` (tech_level+1 как «tech level»),
- первые 8 чисел `DORND` из `DEFAULT_SEED`,
- строку `STATUS: core-online`.

Формат вывода произвольный, но детерминированный.

### 2.8 `crates/elite_tools`

`Cargo.toml`: пакет `elite_tools`, `[lints] workspace = true`, зависимость на `elite_core`.
`src/main.rs`: подкоманда `dump-galaxy0` — печатает 256 строк `index x y economy government tech population productivity`, где `index` — игровой номер системы 0..255 (`system_seeds(index)` = `4 * index` твистов). Без подкоманды — подсказка и код возврата 2.

### 2.9 Корень проекта

- `.gitignore`: `/target`, `**/*.rs.bk`, `/docs/tests/*.tmp`
- `README.md` (русский): что это, как собрать и запустить (`cargo run -p elite_app`, `cargo run -p elite_tools -- dump-galaxy0`, `cargo test --workspace`), источник истины (эталонный репозиторий), статус этапа. Git: локально используется портативный MinGit, репозиторий `https://github.com/3586090-afk/Elite`. `docs/source_map.json` не публикуется.

---

## 3. Проверки (обязательно выполнить и привести реальный вывод)

Рабочая директория: `C:\Users\Darlock\Desktop\Elit NEW\elite-rust`

```powershell
cargo fmt --check
cargo check --all-targets
cargo test --workspace
cargo clippy --all-targets --all-features -- -D warnings
cargo run -p elite_app
cargo run -p elite_tools -- dump-galaxy0   # первые 3 строки + последняя
```

Если `cargo fmt` что-то переформатировал — это нормально, но затем `--check` должен пройти.
Если `clippy` недоступен/падает по инфраструктурной причине — написать это прямо, не выдавать за успех.

---

## 4. Критерий приёмки

- Все 4 команды из п.3 завершаются кодом 0 (кроме случая, когда clippy объективно недоступен — тогда сообщить).
- Тесты из п.2.6 присутствуют все 10 и проходят; допускаются дополнительные
  (в текущей реализации — 12, включая проверку `dump-galaxy0` и 4-твистовой
  нумерации).
- `cargo run -p elite_app` печатает `Lave: system 7` и данные Lave: economy 5, government 3, tech level 5, population 25 → 2.5, productivity 7000.
- `cargo run -p elite_tools -- dump-galaxy0`: первая строка системы 0 —
  `0 2 90 2 1 8 36 11520`, вторая (система 1, четыре твиста) —
  `1 152 205 5 7 6 37 16280`.
- В `elite_core` нет `f32`/`f64`, нет `unsafe`, нет внешних зависимостей.
- Ответ исполнителя: список созданных файлов, реальный вывод команд, что не получилось и почему.
