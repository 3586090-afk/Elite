# T09-B — Стыковка со станцией: ядро проверок и интеграция

**REVISION 1** (29.11.2026). Этап: после T09-A. Приёмка: `docs/tasks/T09B_VERIFY.ps1`.
Корень: `C:\Users\Darlock\Desktop\Elit NEW\elite-rust`.
Эталон только для чтения: `..\elite-source-code-library-main` (кассетная версия, как в T01–T09-A).
Исследование: `docs/tasks/T09B_docking_research.md`. Контекст API: `docs/tasks/T07_flight.md`,
`docs/tasks/T09_station.md`. T09-B реализует **только ядро проверок ISDK** и детерминированное
демо `--dock`; **станции в мире и полёта нет** — вход задаётся сценарием, а интеграция `Game`/
команд и автопилот отложены в T09-C (§5 DEVIATION T09-B-1, T09-B-2).

---

## 0. Факты и поправки к PROJECT_PROMPT

Все числа ниже прочитаны из asm; «стр.» — номера строк в
`library/common/main/subroutine` (кассетная ветка `_CASSETTE_VERSION`), если не сказано иное.

| # | Факт | asm: строки | Что это значит для T09-B |
|---|---|---|---|
| 0.1 | Гейт близости: `JSR MAS4` (OR `x_hi`,`y_hi`,`z_hi`) → `BNE MA65`; затем `LDA INWK / ORA INWK+3 / ORA INWK+6` → `BMI MA65` | `main_flight_loop_part_7_of_16.asm:35-48`, `mas4.asm:21-27` | стыковка вообще рассматривается, только если по каждой оси `\|Δ\| ≤ 127` (hi-байт 0, бит 7 lo-байта 0); провал — **тихий** `MA65` без урона |
| 0.2 | Враждебность: `LDA K%+NI%+32; BMI MA62` | `...part_9_of_16.asm:31-37` | бит 7 AI-байта станции = враждебна → сразу `MA62` (урон/смерть). Enhanced (`NEWB`, бит 2) — `:50-56`; в T09-B только кассетный бит 7 |
| 0.3 | Угол носа: `LDA INWK+14; CMP #214; BCC MA62` | `...part_9_of_16.asm:70-72` | сравнение **байта** sign-magnitude: `214 = 0x80\|86`, т.е. `nosev_z` отрицателен и `\|nosev_z\| >= 86` |
| 0.4 | Курс (только кассета): `JSR SPS4` → XX15; `LDA XX15+2; BMI MA62` | `...part_9_of_16.asm:76-81`, `sps4.asm:15-42`, `tas2.asm:59-155` | XX15 — единичный вектор «корабль→станция» (1.0 = 96); отрицательный z = станция сзади → провал |
| 0.5 | Конус: `CMP #89; BCC MA62` (кассета), `#86` (диск) | `...part_9_of_16.asm:110-111`, `:115-116` | кассетный порог `XX15+2 >= 89` ⇒ 22.0° (диск 86 ⇒ 26.3°) |
| 0.6 | Слот: `LDA INWK+16; AND #%01111111; CMP #80; BCC MA62` | `...part_9_of_16.asm:120-123` | `\|roofv_x_hi\| >= 80` (arccos(80/96) = 33.6°; в комментарии asm `:121` ошибочно «36.6» — см. §5 UNKNOWN U2) |
| 0.7 | Успех: `GOIN` → `LAUN` → `RES4` → `BAY`; `BAY`: `LDA #&FF; STA QQ12` | `...part_9_of_16.asm:132-151`, `bay.asm:25-36` | `DOCKED` = `QQ12 = &FF`; в T09-B это только значение `DockOutcome::Docked` (флаг `Game` — T09-C) |
| 0.8 | Гиперпрыжок пристыкованному запрещён: `LDA QQ12; BNE hy6` | `hyp.asm:65-69` | отказ до расхода топлива; в T09-B — `Game::hyperspace` (см. §2.3 и DEV T09-B-3) |
| 0.9 | Автопилот «C»: `KY19 & DKCMP & SSPR` и станция не враждебна → `JMP GOIN` | `main_flight_loop_part_3_of_16.asm:774-793` | в кассете DOCKIT нет: «C» стыкует мгновенно |
| 0.10 | «Safe zone» — флаг `SSPR = MANY+SST` («станция в пузыре»), а не радиус | `variable/sspr.asm:1-19` | отдельного радиуса 16 нет; в T09-B safe zone не моделируется |
| 0.11 | Спавн станции: `LDA #192; JSR FAROF2` (все `*_hi < 192`) + `JSR NWSPS` | `main_flight_loop_part_14_of_16.asm:131-137`, `:165-168` | вне T09-B (нет мира) |
| 0.12 | Малое столкновение: `MA67`: `LDA #1; STA DELTA`, `LDA #5` → `MA63`/`OOPS` | `main_flight_loop_part_10_of_16.asm:47-57`, `:105-113` | `DELTA < 5` ⇒ `MinorDamage { damage: 5, delta_after: 1 }` |
| 0.13 | Смерть: `MA62`: `LDA DELTA; CMP #5; BCC MA67; JMP DEATH` | `...part_9_of_16.asm:244-267` | `DELTA >= 5` ⇒ `Death`; решение ровно в этой точке |
| 0.14 | DOCKIT — только enhanced (`library/enhanced/main/subroutine/dockit.asm`); в кассете нет | `dockit.asm:39-424` | docking computer вне T09-B (DEV T09-B-2) |
| 0.15 | Автопилот клампит скорость до 22 (`CMP #22`, `LDA #22`) | `dokey.asm:376-383` | только enhanced, вне T09-B |
| 0.16 | Плата 5.0 Cr — только NES (`IF _NES_VERSION`, `LDY #0; LDX #50`) | `tt102.asm:427-467` | вне T09-B; в кассете платы нет |

### 0.1. Поправки к `PROJECT_PROMPT.md` (строки 18–19)

| Пункт PROJECT_PROMPT | Как в asm | Вывод T09-B |
|---|---|---|
| C1. «safe zone radius 16 via mas3» | `SSPR` = `MANY+SST`; спавн по `\|Δ\| < 192` на ось; `mas3` занят высотой над планетой/температурой у солнца | радиус 16 **не вводить**; safe zone не моделируется |
| C2. «nosev_z_hi ≥ 214» | сравнение **байта** sign-magnitude `0x80\|86`; `zinf.asm:66-74` даёт `nosev_z_hi = 96\|&80 = 224` | в модели 1.0 = 24576 порог проверяется через `sm_hi(nosev_z) >= 214`; прямое `hi >= 214` недостижимо |
| C3. «z-component ≥ 86..89» | кассета: `BMI` (знак) + `CMP #89`; диск/enhanced: `CMP #86` без знака | кассета — основной путь: `89` **и** бит 7 снят |
| C4. «bit7 (<128), bit6 (<64) → dock/scoop» | бит 6 проверяется **после** ветвления `CPX #SST / BEQ ISDK` (`part_7:64-65`), т.е. только для scoop/collision (`:67-71`) | для стыковки порог — **128** (точнее `≤127` на ось); бит 6 не применять |
| C5. «failure: DELTA<5 minor damage else DEATH» | подтверждено: `MA62` → `DELTA < 5` → `MA67` (`DELTA=1`, damage 5), иначе `DEATH` | исходы `MinorDamage { damage: 5, delta_after: 1 }` / `Death` по `DELTA`; провал гейта 0.1 — без урона |
| C6. «Docking computer: max speed 22, costs 5.0 Cr» | 22 — enhanced `DOKEY`; 5.0 Cr — только NES; в кассете DOCKIT нет | docking computer и его цена **вне T09-B** |

---

## 1. Модель стыковки

### 1.1. Вход

Вход стыковки — фактический контракт `elite_core::docking` (реализован в T09-B):

```rust
check_docking(&StationApproach, &Orientation, delta: u8) -> DockReport
```

- `StationApproach { position: [i32; 3], hostile: bool }` — станция относительно корабля.
  Позиция в INWK и так хранится относительно нашего корабля (K% — локальный пузырь с кораблём
  в начале координат), поэтому `position` — это `станция − корабль`, в тех же fine units, что
  `FlightState::position` T07 (`1.0 = 24576`; `1 unit = 256 fine`).
- `&Orientation` (T07) — триада корабля `nose`/`roof`/`side`; читаются `orientation.nose[2]`
  (проверка 2) и `orientation.roof[0]` (проверка 5).
- `delta: u8` — `DELTA`, скорость корабля (развилка `MA62`: `DELTA < 5` — урон, иначе смерть).
- XX15 **не** передаётся: он вычисляется из `position` хелпером `unit_vector_96` (§2.1), что
  повторяет цепочку asm `SPS4` → `TAS2` (единичный вектор «корабль→станция», 1.0 = 96).

| Поле/аргумент | Тип | Смысл | asm |
|---|---|---|---|
| `position` | `[i32; 3]` | `x`, `y`, `z` станции относительно корабля, fine units | `INWK+0..8`: lo/hi/sign по осям |
| `hostile` | `bool` | бит 7 AI-байта станции | `K%+NI%+32`, `part_9:31-37` |
| `orientation` | `&Orientation` | `nose[2]` = `nosev_z_hi` (проверка 2), `roof[0]` = `roofv_x_hi` (проверка 5) | `INWK+14`, `INWK+16`; пары lo/hi: `nosev #9-14`, `roofv #15-20`, `sidev #21-26` (`dcs1.asm:73-107`) |
| `delta` | `u8` | `DELTA` | `DELTA` |

`position` нужен **только** гейту близости; углы считаются по `orientation` и
`unit_vector_96(position)` (= XX15), как в asm. Отдельного входного типа-снимка в T09-B нет:
данные передаются тремя аргументами.

### 1.2. Гейт близости (порядок — первым, вне ISDK)

```
для каждой оси i:
    m = |position[i]|                       // знак отдельно, как sign-байт INWK
    hi = m / 256;  lo = m % 256             // x_hi и x_lo 16-битного значения
    если hi != 0      -> MA65 (провал, урона нет)
    если lo & 0x80 != 0 -> MA65 (провал, урона нет)
```

`MAS4` — это `ORA INWK+1 / ORA INWK+4 / ORA INWK+7` (`mas4.asm:21-27`), т.е. именно hi-байты.
Провал — **тихий**: `MA65` просто пропускает стыковку, `MA62` не вызывается.
Итог: проходят оси с `|Δ| ≤ 127` (127 = `0x7F`: hi = 0 и бит 7 lo снят).

### 1.3. Проверки ISDK (кассета), после гейта

| # | Проверка | Код Rust-условия (реализовано) | Провал |
|---|---|---|---|
| 1 | враждебность | `station.hostile == false` | `MA62` |
| 2 | угол носа | `signed_mag_hi(orientation.nose[2]) >= DOCK_NOSEV_Z_HI_MIN` (214) | `MA62` |
| 3 | курс (знак) | `unit_vector_96(position)[2] >= 0` | `MA62` |
| 4 | конус | `unit_vector_96(position)[2] >= DOCK_CONE_Z_HI_MIN` (89) | `MA62` |
| 5 | слот | `abs_hi(orientation.roof[0]) >= DOCK_ROOFV_X_HI_MIN` (80) | `MA62` |

Проверки 3 и 4 в `check_docking` — две отдельные ветки (`unit[2] < 0` → `Heading`, иначе
`unit[2] < 89` → `Cone`), поэтому ловушка asm `BMI` до `CMP #89` воспроизведена буквально:
`unit_vector_96` возвращает `i32`, знак виден напрямую. Если бы XX15 хранился беззнаковым
байтом, `0xE0 = 224` (`−96`) прошёл бы порог 89 — этого быть не должно.

Порог 214 в нашей модели (`1.0 = 24576`, `hi = tdiv(v, 256)`): проходят `nosev_z ∈ [-24576, -22016]`,
потому что `signed_mag_hi(v) = (|hi| & 0x7F) | (0x80 если v < 0)` (величина клампится до 127), и
`signed_mag_hi(-24576) = 0x80|96 = 224`, `signed_mag_hi(-22016) = 0x80|86 = 214`. Байт `+96`
(нос станции «от нас») не проходит.

### 1.4. Исходы

| `DockReport` (возврат) | Когда | asm | 
|---|---|---|
| `outcome = Some(Docked)`, `refusal = None` | все 5 проверок пройдены | `GOIN` → `LAUN`/`RES4`/`BAY`, `QQ12=&FF` |
| `refusal = Some(OutOfRange)`, `outcome = None` | провал **только** гейта 1.2 | `MA65`; урона нет |
| `refusal = Some(<причина 1–5>)`, `outcome = Some(MinorDamage { damage: 5, delta_after: 1 })` | провал проверок 1–5 и `delta < 5` | `MA62` → `MA67` |
| `refusal = Some(<причина 1–5>)`, `outcome = Some(Death)` | провал проверок 1–5 и `delta >= 5` | `MA62` → `DEATH` |

`DockRefusal` содержит все шесть причин (`OutOfRange`, `Hostile`, `NoseAngle`, `Heading`,
`Cone`, `SlotAngle`). Отдельного варианта `Refused` в `DockOutcome` нет: тихий отказ гейта —
это `refusal = Some(OutOfRange)` при `outcome = None`, а провал ISDK всегда даёт исход по
`delta` и причину в `refusal` (удобно для диагностики, в asm место провала нигде не
сохраняется). `MinorDamage` несёт оба числа: `damage = 5` и `delta_after = 1`.

Порядок проверок фиксирован: гейт → враждебность → нос → курс → конус → слот. Поэтому
враждебная станция с плохим носом обязана дать `Hostile`, а не `NoseAngle` (тест
`hostile_check_precedes_nose_check`), а провал гейта — `OutOfRange` при `outcome = None`
(тесты `gate_rejects_*`, `gate_axis_boundaries`).

---

## 2. Rust API (фактически реализовано в T09-B)

### 2.1. `crates/elite_core/src/docking.rs` (реализован)

`lib.rs`: `pub mod docking;` добавлен рядом с существующими модулями (`flight`, `station`),
без перестановок.

```rust
use crate::flight::Orientation;
use crate::ships::tdiv;

pub const DOCK_NOSEV_Z_HI_MIN: u8 = 214;   // 0x80|86, проверка 2
pub const DOCK_CONE_Z_HI_MIN: i32 = 89;    // кассета, 22.0 градуса
pub const DOCK_ROOFV_X_HI_MIN: u8 = 80;    // 33.6 градуса
pub const DOCK_MINOR_DELTA: u8 = 5;        // DELTA < 5 -> урон
pub const DOCK_MINOR_DAMAGE: u8 = 5;       // damage при MA67
pub const DOCK_DELTA_AFTER_HIT: u8 = 1;    // DELTA после удара

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct StationApproach { pub position: [i32; 3], pub hostile: bool }

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum DockRefusal { OutOfRange, Hostile, NoseAngle, Heading, Cone, SlotAngle }

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum DockOutcome {
    Docked,
    MinorDamage { damage: u8, delta_after: u8 },
    Death,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct DockReport { pub refusal: Option<DockRefusal>, pub outcome: Option<DockOutcome> }

pub fn signed_mag_hi(value: i32) -> u8;   // hi-байт sign-magnitude, величина <= 127
pub fn abs_hi(value: i32) -> u8;          // |hi-байт| без знака
pub fn unit_vector_96(v: [i32; 3]) -> [i32; 3]; // XX15: max(|v|) -> 96
pub fn check_docking(station: &StationApproach, orientation: &Orientation, delta: u8) -> DockReport;
```

Приватные детали (реализованы, но не экспортируются): `HI_SCALE: i32 = 256`,
`UNIT_96: i64 = 96`, `SIGN_BIT: u8 = 0x80`, `MAG_LIMIT: u32 = 127`, `in_docking_range(position)`,
`failure_outcome(delta)`.

Поведение (реализовано):

- Гейт (`in_docking_range`): для каждой оси `m = |position[i]|` (в `i64`, без паники на
  `i32::MIN`); провал, если `m >= 256` или `m & 0x80 != 0`; иначе ось проходит. Проходят оси
  с `|Δ| <= 127` (§1.2). Провал гейта — `DockReport { refusal: Some(OutOfRange), outcome: None }`.
- После гейта причина ищется строго по порядку: `hostile` → `signed_mag_hi(orientation.nose[2]) < 214`
  → `unit_vector_96(position)[2] < 0` → `< 89` → `abs_hi(orientation.roof[0]) < 80`; `None` — успех.
- `failure_outcome(delta)`: `delta < 5` → `MinorDamage { damage: 5, delta_after: 1 }`, иначе `Death`.
- `signed_mag_hi`: `hi = tdiv(value, 256)`, величина `|hi|`, кламп `127`, знак — бит 7;
  `signed_mag_hi(24576) = 96`, `signed_mag_hi(-24576) = 224`.
- `abs_hi`: `|hi|` без знакового бита (`abs_hi(-(80*256)) = 80`).
- `unit_vector_96`: пропорционально масштабирует вектор так, чтобы `max(|v|)` стал `96`
  (в `i64`, усечение к нулю); нулевой вектор → `[0,0,0]`. Это XX15-приближение `TAS2`/`NORM`;
  см. DEVIATION T09-B-6.
- `check_docking` — чистая функция без мутаций, только `i32`/`i64`/`u8`, без `float` и `unsafe`.

### 2.2. `crates/elite_app/src/dock_demo.rs` (реализован) и `main.rs`

```rust
pub const STATUS_LINE: &str = "STATUS: t09b-dock-ok";
pub fn dock_lines() -> Vec<String>;   // 11 сценариев + STATUS_LINE = 12 строк
```

Приватные детали: `const UNIT: i32 = 24576`, `const HI: i32 = 256`, базисы `GOOD_NOSE`,
`GOOD_ROOF`, `GOOD_SIDE`, `struct Scenario { name, position, hostile, nose, roof, delta }`,
`const SCENARIOS: [Scenario; 11]`, `fn refusal_label(DockRefusal) -> &'static str`,
`fn report_line(name, DockReport) -> String`, `fn scenario_line(&Scenario) -> String`.

`main.rs`: ветка `Some("--dock" | "dock") => run_dock_mode()`, функция печатает `dock_lines()`
построчно и возвращает `ExitCode::SUCCESS`; в `print_usage` добавлена строка про `--dock`.
Аргумент после `--dock` игнорируется (`run_dock_mode()` не читает `args`).
`lib.rs` (elite_app): `pub mod dock_demo;` — без реэкспорта остальных символов.

`refusal_label` — `out_of_range`, `hostile`, `nose_angle`, `heading`, `cone`, `slot_angle`;
это то, что попадает в `refused(<reason>)` и `death (<reason>)` (§3.1).

### 2.3. Интеграция `Game` / `commands` — НЕ реализована (отложено в T09-C)

В T09-B **нет** `Game::try_dock`, `Game::station_docking`/`set_station_docking`,
`Game::launch`, `Game::hyperspace`, `JumpError::Docked`, команды `launch`, новых строк
`help_text` и диспетчера `commands::dock`. Текущее состояние (как в T08): `Game::dock()`
ставит флаг `DOCKED`, `dock` печатает `DOCKED`, `jump` при `DOCKED` не отказывает,
`Game::jump` сбрасывает флаг.

План T09-C (не выдавать за готовое; имена типов определит сам этап):

- `Game` хранит `Option<StationApproach>`; геттер/сеттер — `station_docking` /
  `set_station_docking`.
- `Game::try_dock` — `Result<DockReport, E>`: при отсутствии входа — ошибка «станции нет»,
  иначе `check_docking(station, &pose, delta)`; `Docked` выставляет флаг, `MinorDamage`/`Death`
  флаг не трогают (нет модели щитов).
- `Game::launch` — снимает `DOCKED`, возвращает `bool` (был ли пристыкован).
- `Game::hyperspace` — при `DOCKED` возвращает `Err(JumpError::Docked)` (`hyp.asm:65-69`),
  иначе делегирует в `Game::jump`; сам `Game::jump` остаётся нетронутым ради теста T08
  `dock_flag_status_and_jump_reset`.
- `commands`: `dock` — диспетчер `DOCKED` / `MINOR-DAMAGE 5 (DELTA 1)` / `DEATH (<reason>)` /
  `REFUSED(<reason>)` при заданном входе и легаси `DOCKED` без входа; команда `launch`;
  `jump` вызывает `Game::hyperspace`; две строки в `help_text`.
- Только после этого появятся `--dock <name>` и `--dock-test` (§3.2).

### 2.4. Правила этапа

Только `std`; в `crates/elite_core/src` и `crates/elite_app/src` нет `f32`/`f64` и `unsafe`
(даже в комментариях); внешних крейтов нет; правки существующих файлов — точечный `edit`,
файлы целиком не перезаписывать; поведение `--play`, `--demo`, `--scene`, `--station`,
`--flight`, `--voice` и вывода без аргументов не меняется.

---

## 3. CLI / демо

### 3.1. `elite_app --dock` (реализовано)

Прогоняет 11 детерминированных сценариев `dock_demo::SCENARIOS` через `check_docking` и
печатает ровно 12 строк: по строке на сценарий, затем `STATUS: t09b-dock-ok`; exit 0.
Аргумент после `--dock` игнорируется.

Общие значения: `GOOD_NOSE = (0,0,-24576)`, `GOOD_ROOF = (24576,0,0)`, `GOOD_SIDE = (-24576,0,0)`
(триада `Orientation`); если в таблице не сказано иное, `nose = GOOD_NOSE`, `roof = GOOD_ROOF`,
`hostile = false`, `DELTA = 8`. `HI = 256`, `UNIT = 24576`; `position` — fine units (§1.1).

| # | name | position | nose | roof | DELTA | hostile | XX15 = `unit_vector_96(position)` | Строка вывода |
|---|---|---|---|---|---|---|---|---|
| 1 | `success` | (0,0,100) | GOOD_NOSE | GOOD_ROOF | 8 | нет | `[0,0,96]` | `dock success: docked` |
| 2 | `gate_hi` | (300,0,0) | GOOD_NOSE | GOOD_ROOF | 8 | нет | `[96,0,0]` | `dock gate_hi: refused(out_of_range)` |
| 3 | `gate_lo_bit` | (0,0,200) | GOOD_NOSE | GOOD_ROOF | 8 | нет | `[0,0,96]` | `dock gate_lo_bit: refused(out_of_range)` |
| 4 | `hostile` | (0,0,100) | GOOD_NOSE | GOOD_ROOF | 8 | да | `[0,0,96]` | `dock hostile: death (hostile)` |
| 5 | `nose_85` | (0,0,100) | (0,0,-21760) | GOOD_ROOF | 4 | нет | `[0,0,96]` | `dock nose_85: minor-damage 5 (delta 1)` |
| 6 | `nose_85_fast` | (0,0,100) | (0,0,-21760) | GOOD_ROOF | 5 | нет | `[0,0,96]` | `dock nose_85_fast: death (nose_angle)` |
| 7 | `cone_88` | (96,0,88) | GOOD_NOSE | GOOD_ROOF | 5 | нет | `[96,0,88]` | `dock cone_88: death (cone)` |
| 8 | `slot_79` | (0,0,100) | GOOD_NOSE | (-20224,0,0) | 4 | нет | `[0,0,96]` | `dock slot_79: minor-damage 5 (delta 1)` |
| 9 | `boundaries` | (96,0,89) | (0,0,-22016) | (-20480,0,0) | 8 | нет | `[96,0,89]` | `dock boundaries: docked` |
| 10 | `heading` | (0,0,-100) | GOOD_NOSE | GOOD_ROOF | 5 | нет | `[0,0,-96]` | `dock heading: death (heading)` |
| 11 | `nose_positive` | (0,0,100) | (0,0,24576) | GOOD_ROOF | 8 | нет | `[0,0,96]` | `dock nose_positive: death (nose_angle)` |

Пояснения (числа из asm): `-21760 = -(85*256)` даёт `signed_mag_hi = 0x80|85 = 213 < 214`;
`-22016 = -(86*256)` даёт ровно `214`; `96/0/88` даёт XX15+2 = 88 `< 89`; `96/0/89` — ровно
`89`; `-20224 = -(79*256)` даёт `abs_hi = 79 < 80`; `-20480 = -(80*256)` — ровно `80`;
`(0,0,-100)` даёт XX15+2 = `-96 < 0` (`Heading`), а не «большой положительный байт»;
`+24576` в носе даёт `signed_mag_hi = 96`, порог 214 недостижим.

Формат строки ровно один из четырёх:

```
dock <name>: docked
dock <name>: refused(<reason>)
dock <name>: minor-damage <damage> (delta <delta_after>)
dock <name>: death (<reason>)
```

`<reason>` — `out_of_range`, `hostile`, `nose_angle`, `heading`, `cone`, `slot_angle`
(`refusal_label` в `dock_demo.rs`); `<damage>`/`<delta_after>` — поля `MinorDamage` (`5`/`1`).
Строки печатаются в порядке таблицы, последняя — `STATUS: t09b-dock-ok`.

Фактический вывод (сверено запуском `cargo run -q -p elite_app -- --dock`, exit 0):

```
dock success: docked
dock gate_hi: refused(out_of_range)
dock gate_lo_bit: refused(out_of_range)
dock hostile: death (hostile)
dock nose_85: minor-damage 5 (delta 1)
dock nose_85_fast: death (nose_angle)
dock cone_88: death (cone)
dock slot_79: minor-damage 5 (delta 1)
dock boundaries: docked
dock heading: death (heading)
dock nose_positive: death (nose_angle)
STATUS: t09b-dock-ok
```

### 3.2. `--dock <name>` и `--dock-test` — НЕ реализованы (отложено в T09-C)

В T09-B этих режимов нет: `--dock` не принимает имя, отдельного `--dock-test` нет. План
(после интеграции `Game`/`commands`, §2.3): `--dock <name>` — одна строка из §3.1, неизвестное
имя → stderr `No such dock scenario: <name>` и exit 2 (как `--station` T09-A); `--dock-test` —
ASCII-сценарий `Game`: `dock` → `status` → отказ прыжка → `launch` → `status` + статус
`t09b-dock-test-ok`. Приёмка T09-B (§6) эти режимы **не** требует.

### 3.3. Совместимость режимов

Добавлен только `--dock` (и строка о нём в `--help`). Без аргументов, `--play`, `--demo`,
`--scene`, `--station`, `--flight`, `--voice` не меняются; команды `dock`/`jump`/`help`
остаются контрактом T08 (`dock` → `DOCKED`, прыжок при `DOCKED` не отказывает).

---

## 4. Тесты

### 4.1. `crates/elite_core/tests/docking_math.rs` — 17 тестов (реализовано)

Ожидаемые значения берутся из §0/§1 (asm) и research, не из реализации. Тесты:

| # | Тест | Что фиксирует |
|---|---|---|
| 1 | `success_docks_with_good_pose` | `(0,0,100)`, хорошая поза, `DELTA 8` → `refusal = None`, `outcome = Some(Docked)` |
| 2 | `gate_rejects_out_of_range_hi` | `(300,0,0)` → `OutOfRange`, `outcome = None` (`hi != 0`) |
| 3 | `gate_rejects_high_low_bit` | `(0,0,200)` → `OutOfRange`, `outcome = None` (бит 7 lo) |
| 4 | `hostile_station_is_death` | `hostile = true` + `DELTA 8` → `Hostile` + `Death` |
| 5 | `nose_85_degrees_takes_minor_damage` | `signed_mag_hi(-(85*256)) = 213`; `DELTA 4` → `NoseAngle` + `MinorDamage{5,1}` |
| 6 | `nose_85_degrees_at_delta_5_is_death` | та же поза, `DELTA 5` → `Death` (граница `DELTA >= 5`) |
| 7 | `approach_cone_88_is_death` | XX15+2 = 88 `< 89` → `Cone` + `Death` |
| 8 | `slot_angle_79_takes_minor_damage` | `abs_hi(-(79*256)) = 79`; `DELTA 4` → `SlotAngle` + `MinorDamage{5,1}` |
| 9 | `exact_boundaries_still_dock` | 214 / 89 / 80 ровно на порогах → `Docked` |
| 10 | `heading_behind_station_is_death` | `(0,0,-100)` → XX15+2 = −96 → `Heading` + `Death` |
| 11 | `positive_nose_is_nose_angle_death` | `nosev_z = +96` → `signed_mag_hi = 96` → `NoseAngle` + `Death` |
| 12 | `signed_mag_hi_encodes_sign_in_bit_7` | `-24576 → 224`, `24576 → 96`, `-(80*256) → 0x80\|80` |
| 13 | `abs_hi_drops_the_sign_bit` | `abs_hi(-(80*256)) = 80`, `abs_hi(24576) = 96`, `abs_hi(0) = 0` |
| 14 | `unit_vector_96_normalises_to_96` | `[0,0,100] → [0,0,96]`, `[96,0,89] → [96,0,89]`, `[0,0,-50] → [0,0,-96]` |
| 15 | `gate_axis_boundaries` | `127` гейт проходит; `128`, `256`, `-256` → `OutOfRange`, `outcome = None` |
| 16 | `hostile_check_precedes_nose_check` | враждебность раньше носа: плохой нос + `hostile` → `Hostile` |
| 17 | `minor_damage_threshold_is_delta_5` | `DOCK_MINOR_DELTA = 5`, `DOCK_MINOR_DAMAGE = 5`; `DELTA 4 → MinorDamage`, `5 → Death` |

### 4.2. Unit-тесты в `crates/elite_core/src/docking.rs` — 6 (реализовано)

`#[cfg(test)] mod tests`: `gate_rejects_far_or_high_low_bit`, `nose_angle_threshold_and_delta_outcome`,
`cone_boundary_and_heading`, `slot_angle_boundary`, `success_and_hostile_station`,
`helpers_cover_sign_magnitude_and_scaling`. Они повторяют границы 214/213, 89/88, 80/79 и
развилку `DELTA 4/5` на приватных хелперах.

### 4.3. Unit-тесты в `crates/elite_app/src/dock_demo.rs` — 3 (реализовано)

`every_line_matches_the_t09b_table` (12 строк дословно, включая `STATUS`), 
`status_is_last_and_scenario_names_are_unique`, `refusal_labels_are_snake_case`
(шесть меток `out_of_range`…`slot_angle`).

### 4.4. Согласование таблицы сценариев

Таблица §3.1 — эталон для теста `every_line_matches_the_t09b_table` и для приёмки §6:
11 строк в порядке `SCENARIOS` + `STATUS: t09b-dock-ok` = 12. Значения `dock_demo.rs`
(`GOOD_NOSE`, `GOOD_ROOF`, `-(85*HI)`, `-(86*HI)`, `-(79*HI)`, `-(80*HI)`, позиции
`(96,0,88)`/`(96,0,89)`/`(0,0,-100)`) сверены с этим выводом
`cargo run -q -p elite_app -- --dock`; расхождение хотя бы одной строки — провал приёмки.
Отдельного интеграционного файла `crates/elite_app/tests/dock_demo.rs` в T09-B **нет**:
CLI-поверхность проверяется приёмкой §6 и unit-тестом модуля.

---

## 5. DEVIATION / UNKNOWN

1. **DEVIATION T09-B-1 (объём T09-B).** Реализованы только ядро проверок `ISDK`
   (`elite_core::docking`) и детерминированное демо `--dock`. Станции в мире нет, полёта нет,
   спавна (`NWSPS`, `part_14:165-168`), `SSPR`, вращения станции и безопасной зоны нет. Вход
   задаётся сценарием (`StationApproach` + `&Orientation` + `delta`), а не вычисляется из
   `FlightState`; `delta` не хранится в `Game`.
2. **DEVIATION T09-B-2 (интеграция `Game`/`commands` — T09-C).** `Game::try_dock`,
   `Game::station_docking`/`set_station_docking`, `Game::launch`, `Game::hyperspace`,
   `JumpError::Docked` и тип ошибки «станции нет», диспетчер `commands::dock`, команда `launch`,
   отказ прыжка при `DOCKED` и строки `help_text` **не реализованы**. Сейчас действует контракт
   T08: `Game::dock()` ставит флаг, `dock` печатает `DOCKED`, `jump` при `DOCKED` не
   отказывает. План — §2.3; выдавать его за готовое нельзя.
3. **DEVIATION T09-B-3 (docking computer — T09-C).** DOCKIT
   (`enhanced/dockit.asm`), `auto`, `DOKEY` (кламп 22) и плата 5.0 Cr (NES,
   `tt102:427-467`) не реализуются: в кассете автопилота нет («C» ведёт прямо в `GOIN`,
   `part_3:774-793`). `DockControls`/`docking_computer_step` из research — вне T09-B.
4. **DEVIATION T09-B-4 (нет модели щитов).** В `Commander` нет энергии/щитов, поэтому
   `MinorDamage { damage: 5, delta_after: 1 }` и `Death` — только поля отчёта; `OOPS`/`DEATH`
   и потеря груза (`part_10:105-113`) не эмулируются, состояние игры не меняется (интеграция
   появится в T09-C вместе с `Game`).
5. **DEVIATION T09-B-5 (нет туннеля и экранов).** `LAUN`/`RES4`/`BAY`, туннель, переход на
   Status и флаг `QQ12` не реализуются: `Docked` — только значение `DockOutcome`.
6. **DEVIATION T09-B-6 (XX15 — max-масштаб).** `unit_vector_96` делает пропорциональный
   масштаб так, чтобы `max(|v|)` стал `96` (с усечением к нулю), тогда как asm `TAS2` сдвигает
   16-битный вектор влево и вызывает `NORM` (истинная нормализация по длине). Для сценариев
   §3.1 это даёт ровно нужные байты XX15 (`96`, `88`, `89`, `−96`), но в полёте T09-C
   нормализацию следует делать по T07 (`isqrt` + масштаб 24576).
7. **DEVIATION T09-B-7 (`docs/STATUS.md`).** Содержательно не обновляется: это отдельный шаг
   ревьюера, чтобы T09-B не расширял область записи; приёмка проверяет только наличие файла.
8. **UNKNOWN T09-B-U1 (единицы позиции — противоречие research).** Research §5 объявляет
   «Δ в единицах INWK, 1 unit = 256 fine units», а §6.6 — «128/256 → 32768/65536»; таблица
   research при этом даёт `(0,0,100) → Docked`. По asm (`part_7:35-48`) `hi` и `lo` — байты
   16-битного значения, поэтому реализация проверяет `|Δ| >= 256` (hi != 0) и `|Δ| & 0x80`
   (бит 7 lo): проходят оси с `|Δ| <= 127` **в fine units**, без множителя 256. Сценарии §3.1
   задают `position` прямо в fine units; если умножить их на 256, `success`/`boundaries`
   перестанут проходить гейт — это признак ошибки.
9. **UNKNOWN T09-B-U2 (градусы слота).** Комментарий asm `part_9:121` говорит «36.6 degrees»,
   но `arccos(80/96) = 33.56`, и deep dive «Docking checks» даёт 33.6°. В коде — число `80`,
   в текстах — 33.6°.
10. **UNKNOWN T09-B-U3 (порог 214 как байт).** `214 = 0x80 | 86` — sign-magnitude, а не
    знаковое число; в нашей модели (`1.0 = 24576`) это `signed_mag_hi(nosez) >= 214`, т.е.
    `nosez ∈ [-24576, -22016]`. Прямое сравнение `hi >= 214` невозможно (|hi| <= 96).
11. **UNKNOWN T09-B-U4 (без 6502).** На реальном 6502/эмуляторе не проверялось: сверка — asm
    (`part_7`, `part_9`, `part_10`, `bay.asm`, `hyp.asm`), research и эта спека. DOCKIT,
    `auto`, `SSPR` и спавн станции не проверялись вовсе (вне T09-B).

---

## 6. Приёмка

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T09B_VERIFY.ps1"
```

Скрипт `docs/tasks/T09B_VERIFY.ps1` (ASCII-only, UTF-8 без BOM, как `T09_VERIFY.ps1`;
запуск `elite_app` — через `Start-Process` с `EnableRaisingEvents` и fallback по
`$LASTEXITCODE`) выполняет ровно 12 шагов:

1. **files-present.** Существуют: `docs/tasks/T09B_docking.md`, `docs/tasks/T09B_VERIFY.ps1`,
   `crates/elite_core/src/docking.rs`, `crates/elite_core/tests/docking_math.rs`,
   `crates/elite_app/src/dock_demo.rs`, `crates/elite_app/src/lib.rs`,
   `crates/elite_app/src/main.rs`, `docs/STATUS.md` (только наличие; содержательно не
   обновляется, см. DEV T09-B-7).
2. **clean.** В `crates/elite_core/src` и `crates/elite_app/src` нет `f32`/`f64` и `unsafe`;
   в `crates/*/Cargo.toml` нет внешних зависимостей.
3. **fmt.** `cargo fmt --check` — exit 0.
4. **check.** `cargo check --all-targets` — exit 0.
5. **clippy.** `cargo clippy --all-targets --all-features -- -D warnings` — exit 0.
6. **build.** `cargo build -q -p elite_app` и наличие `target\debug\elite_app.exe`.
7. **docking-math-tests.** `cargo test -p elite_core --test docking_math` —
   `test result: ok`, passed >= 10 (фактически 17).
8. **docking-lib-tests.** `cargo test -p elite_core --lib docking::` — `test result: ok`,
   passed >= 5 (фактически 6 unit-тестов модуля).
9. **dock-demo.** `elite_app --dock`: exit 0; ровно 12 непустых строк; первая —
   `dock success: docked`; последняя — `STATUS: t09b-dock-ok`; все 11 строк §3.1 сверяются
   посимвольно (anchored regex), например: `dock gate_hi: refused(out_of_range)`,
   `dock gate_lo_bit: refused(out_of_range)`, `dock hostile: death (hostile)`,
   `dock nose_85: minor-damage 5 (delta 1)`, `dock nose_85_fast: death (nose_angle)`,
   `dock cone_88: death (cone)`, `dock slot_79: minor-damage 5 (delta 1)`,
   `dock boundaries: docked`, `dock heading: death (heading)`,
   `dock nose_positive: death (nose_angle)`.
10. **dock-help.** `elite_app --help` — exit 0 и содержит `--dock`.
11. **keyboard-unchanged.** `elite_app --play` со stdin `status`, `dock`, `status`, `jump 55`,
    `status`, `quit`: exit 0; якоря (ASCII): `DOCKED` ровно 2 раза (вывод `dock` + статус
    пристыкованного), `Lave (system 7)` ровно 3 раза (два статуса + строка прыжка),
    `system 55` ровно 2 раза (строка прыжка + финальный статус). Это подтверждает, что
    контракт T08 не изменён: `dock` печатает `DOCKED`, прыжок при `DOCKED` по-прежнему
    разрешён (интеграция — T09-C).
12. **regressions.** `T05_VERIFY.ps1`, `T06_VERIFY.ps1`, `T07_VERIFY.ps1`, `T08_VERIFY.ps1`,
    `T09_VERIFY.ps1` — каждый шаг exit 0.

**Итог.** Только если все 12 шагов дали exit 0, печатается `T09B ACCEPT` и скрипт завершается
с кодом 0; иначе — `T09B REJECT: <шаги>` и код 1.
