# T09-B — Стыковка со станцией: исследование эталона (asm)

**REVISION 1** (29.11.2026). Этап после T09-A. Корень: `C:\Users\Darlock\Desktop\Elit NEW\elite-rust`.
Эталон (только чтение): `..\elite-source-code-library-main\library` — кассетная версия (T01–T09).
API-контекст: `docs\tasks\T07_flight.md` и `docs\tasks\T09_station.md` §6. Rust-код не пишется.
Главное: сами проверки — `ISDK` в `main_flight_loop_part_9_of_16.asm` (+ гейт близости в part 7);
`dockit.asm` — автопилот **docking computer** enhanced-версий, в кассете его нет («C» стыкует мгновенно).

## 1. Точные условия стыковки (метки/строки asm)

| # | Проверка | Файл:строки | Код | Порог |
|---|---|---|---|---|
| 0 | Гейт близости | `main_flight_loop_part_7_of_16.asm:35-48` | `JSR MAS4` = OR `x_hi`(#1), `y_hi`(#4), `z_hi`(#7), `BNE MA65`; затем `LDA INWK / ORA INWK+3 / ORA INWK+6` (lo #0,#3,#6), `BMI MA65` | hi = 0 ⇒ \|Δ\| < 256; бит 7 OR(lo) = 0 ⇒ \|Δ\| < 128 |
| 1 | Враждебность станции | `main_flight_loop_part_9_of_16.asm:31-37` | `LDA K%+NI%+32; BMI MA62` (enhanced: `NEWB` бит 2, `:50-56`) | бит 7 AI-байта = 0 |
| 2 | Угол подхода | `...part_9_of_16.asm:70-72` | `LDA INWK+14; CMP #214; BCC MA62` | `nosev_z_hi >= 214` (байт) |
| 3 | Курс (только кассета) | `...part_9_of_16.asm:76-81` | `JSR SPS4` → XX15; `LDA XX15+2; BMI MA62` | z вектора на станцию > 0 |
| 4 | Конус подхода | `...part_9_of_16.asm:110-111` | `CMP #89; BCC MA62` (диск: `#86`, `:115-116`) | XX15+2 >= 89 ⇒ 22.0° |
| 5 | Горизонтальность слота | `...part_9_of_16.asm:120-123` | `LDA INWK+16; AND #%01111111; CMP #80; BCC MA62` | \|roofv_x_hi\| >= 80 ⇒ 33.6° |
| 6 | Успех → GOIN / DOCKED | `...part_9_of_16.asm:132-151`, `bay.asm:35-36` | `LAUN`, `RES4`, `JMP BAY`; `LDA #&FF; STA QQ12` | QQ12 = &FF |

Кодировка чисел (иначе пороги не сходятся): знак — бит 7 старшего байта, величина — остальные биты
(sign-magnitude), `1.0 = 96` в hi (`zinf.asm:46-74`: `nosev_z_hi = 96|&80`). Поэтому `214 = 0x80|86`: проход
только при **отрицательном** z носа станции и \|nosev_z\| >= 86 (`cos(t) >= 86/96` ⇒ t <= 26.3°); байт 96 не проходит.

## 2. Порядок проверок и что берётся из asm

Порядок: гейт близости (part 7) → враждебность → угол носа → курс → конус → слот → GOIN; провал гейта — тихий `MA65` (урона нет), провал ISDK — `MA62` (урон/смерть, §3).
Из asm: `x_hi/y_hi/z_hi` = #1/#4/#7, `lo` = #0/#3/#6; `nosev_z_hi` = #14, `roofv_x_hi` = #16 (пары
lo/hi: nosev #9-14, roofv #15-20, sidev #21-26 — `dcs1.asm:73-107`, `dockit.asm:357-365`); XX15 —
нормированный вектор «станция→корабль» (кассета `SPS4`, enhanced `SPS1`); только целочисленные сравнения.

«Safe zone» в asm — не радиус, а флаг `SSPR = MANY+SST` (`variable/sspr.asm:1-19`, «станция в пузыре»);
станция спавнится при \|Δ\| < **192** на ось от точки «планета + 2·nosev» (`...part_14:131-137`, `FAROF2 #192`),
а `mas3.asm` занят высотой над планетой (`...part_15:205-256`) и температурой у солнца — см. §6.

## 3. Исходы и где принимается решение

1. **DOCKED** — все проверки прошли: `GOIN` → `LAUN` (туннель) → `RES4` → `BAY`; `BAY` ставит `QQ12=&FF`
   (`bay.asm:35-36`) и открывает Status. Гиперпрыжок запрещён: `hyp.asm:67-74` → `hy6-docked.asm:22-91`
   печатает «DOCKED» (кассета — токен 129, enhanced — 205); огонь не обрабатывается — только доковая ветка
   `tt102.asm:582-616`, `:939-960`.
2. **Малый урон** — `MA62` (`part_9:244-267`): при `DELTA < 5` → `MA67` (`part_10:47-57`): `DELTA = 1`,
   damage = 5 → `MA63`/`OOPS` (`part_10:105-113`); выживание не гарантировано (щиты).
3. **Смерть** — `MA62`: `DELTA >= 5` → `JMP DEATH` (`part_9:262-267`), решение ровно в этой точке по `DELTA`;
   Enhanced/NES: при автопилоте `MA62` принудительно ведёт в `GOIN` (`part_9:248-254`).

## 4. Предлагаемый API Rust (без реализации)

Новый модуль `crates/elite_core/src/docking.rs` (+ `pub mod docking;` в `lib.rs`), типы T07/T09 переиспользуются.

```rust
pub const DOCK_NOSEV_Z_HI_MIN: u8 = 214;   // 0x80|86
pub const DOCK_CONE_Z_HI_MIN: u8 = 89;     // кассета 22.0°; диск — 86
pub const DOCK_ROOFV_X_HI_MIN: u8 = 80;    // 33.6°
pub const DOCK_RANGE: (i32, i32) = (256, 128); // hi==0, бит 7 lo==0
pub const DOCK_MINOR_DELTA: u8 = 5;        // DELTA < 5 -> урон; DOCK_HARD_DELTA = 1
pub const DOCKING_COMPUTER_MAX_SPEED: u8 = 22;
pub const DOCK_IDEAL_DISTANCE: i32 = 8 * 24576; // DCS1 x2; DOCK_ABORT_DISTANCE = 157
pub struct Station { pub position: [i32; 3], pub orientation: Orientation }
pub struct DockShip<'a> { pub flight: &'a FlightState, pub delta: u8 }
pub enum DockRefusal { OutOfRange, Hostile, NoseAngle, Heading, Cone, SlotAngle }
pub enum DockOutcome { Docked, MinorDamage { damage: u8 }, Death }
pub struct DockReport { pub refusal: Option<DockRefusal>, pub outcome: Option<DockOutcome> }
pub enum DockMode { HeadForPlanet, AimAtSlot, RefineApproach, AlignRoll, Hold, Abort }
pub struct DockControls { pub speed: u8, pub accel: i32, pub roll: i32, pub pitch: i32, pub mode: DockMode }
pub fn signed_mag_hi(value: i32) -> u8;
pub fn in_docking_range(delta: [i32; 3]) -> bool;          // §1 гейт 0
pub fn nose_angle_ok(nose: [i32; 3]) -> bool;              // §1 проверка 2
pub fn heading_in_cone(unit_to_station: [i32; 3]) -> bool; // §1 проверки 3+4
pub fn slot_horizontal(roof: [i32; 3]) -> bool;            // §1 проверка 5
pub fn check_docking(station: &Station, ship: &DockShip) -> DockReport; // + apply_failure(...) -> Option<u8>
pub fn docking_computer_step(station: &Station, ship: &DockShip) -> DockControls;
```

`check_docking` — чистая функция (без мутаций и float, только `i32`/`u8`, правила T06/T07/T09).
`docking_computer_step` повторяет ветки DOCKIT (`dockit.asm:39-424`): `SSPR==0` → `HeadForPlanet`;
вектор далеко → `GOPL`; `nosev . XX15 < 35` → `AimAtSlot` (идеальная точка — 8 unit vectors, `DCS1`×2);
иначе refine (`RAT2=0`, `INWK+30=0`, roll ±2, pitch ±2); `|x|`/`|y|` >= 6 → `Hold`; `|roofv . sidev|`
hi >= 33 → `AlignRoll`; `K < 157` → `Abort`. В DOKEY скорость клампится до 22 (`dokey.asm:376-383`).

## 5. Тест-таблица (числа из asm; Δ в единицах INWK, 1 unit = 256 fine units T07)

| # | Δ = (x,y,z) | hostile | nosev_z_hi | XX15+2 | roofv_x_hi | DELTA | Ожидание |
|---|---|---|---|---|---|---|---|
| 1 | (0,0,100) | нет | 224 (\|−96\|) | 96 | 96 | 8 | `Docked` |
| 2 | (0,0,200) | нет | 224 | 96 | 96 | 8 | `OutOfRange`, урона нет |
| 3 | (300,0,0) | нет | 224 | 96 | 96 | 8 | `OutOfRange` (hi != 0) |
| 4 | (0,0,100) | да | 224 | 96 | 96 | 8 | `Death` (hostile) |
| 5 | (0,0,100) | нет | 213 (0x80\|85) | 96 | 96 | 4 | `MinorDamage{5}`, DELTA→1 |
| 6 | (0,0,100) | нет | 224 | 88 | 96 | 5 | `Death` (конус: 88 < 89) |
| 7 | (0,0,100) | нет | 224 | 96 | 79 | 4 | `MinorDamage{5}` (слот: 79 < 80) |
| 8 | (0,0,100) | нет | 214 (0x80\|86) | 89 | 0xD0 (\|−80\|) | 8 | `Docked` (ровно на границах) |
| 9 | (0,0,100) | нет | 224 | 0xE0 (−96) | 96 | 5 | `Death` (курс, проверка 3) |
| 10 | (0,0,100) | нет | 96 (+96) | 96 | 96 | 8 | `Death` (нос станции «от нас») |
| 11 | — | нет | — | — | — | — | C + DKCMP + SSPR + friendly → `Docked` (`part_3:776-793`); autopilot: DELTA ≤ 22 (`dokey.asm:376-383`) |

## 6. DEVIATION / открытые вопросы

1. **T09-B-1 (версия и углы).** База T01–T09 — кассета: ISDK содержит проверку 3 (знак `XX15+2`) и
   конус `#89` (22.0°); диск/enhanced убирают проверку 3 и берут `#86` (26.3°) — предлагаю кассету
   основным путём. Комментарий `part_9:121` говорит «36.6 degrees», но arccos(80/96) = 33.6° (как в deep
   dive «Docking checks»): в коде/тестах — 33.6°, число `80` — как в asm.
2. **T09-B-2 (кодировка).** «nosev_z_hi >= 214» — сравнение **байта** sign-magnitude, а не знакового
   числа: `signed_mag_hi(nosev_z) >= 214` (z отрицательный, \|z\|hi >= 86). Прямое `hi >= 214` в нашей
   модели (1.0 = 24576, hi = ±96) недостижимо — главная ловушка портирования.
3. **T09-B-3 (гейт близости).** В `PROJECT_PROMPT.md` (FLIGHT) — «\|Δ\|<256 по осям, затем биты 7/6
   lo-байтов». По asm для стыковки: hi==0 (\|Δ\|<256) **и** бит 7 lo (\|Δ\|<128); бит 6 (\|Δ\|<64)
   применяется только к scoop/collision: станция уходит в ISDK раньше (`part_7:64-65` vs `:67-71`).
4. **T09-B-4 (safe zone).** «safe zone radius 16 (mas3)» из PROJECT_PROMPT в asm не подтверждается:
   `SSPR` — это `MANY+SST`, спавн по \|Δ\|<192 на ось (`part_14:131-137`), `mas3` занят планетой/солнцем.
   Предлагаю не вводить радиус 16, а моделировать safe zone как «станция есть в локальном пузыре».
5. **T09-B-5 (docking computer).** «max speed 22 / 5.0 Cr»: 22 — enhanced DOKEY (`dokey.asm:376-383`);
   плата 5.0 Cr — только NES (`tt102.asm:449-467`). В кассете автопилота нет: «C» при `DKCMP & SSPR &
   !hostile` мгновенно ведёт в `GOIN` (`part_3:774-793`). Предлагаю реализовать enhanced-DOCKIT
   отдельным слоем, 5.0 Cr считать отклонением.
6. **UNKNOWN / OPEN.** Малый урон — `OOPS(damage=5)` (`part_10:105-113`): «не смертельно» не
   гарантировано, в тестах фиксировать только damage/DELTA. На 6502/эмуляторе не проверялось: сверка —
   asm, deep dive «Docking checks» / «The space station safe zone» и эта спека. Открыто: полный DOCKIT
   (RAT/RAT2/CNT2, TA151, TAS4/TAS2, DCS1) или слой `DockControls` с фикстурой на 8–12 тиков (предлагаю
   второе); единицы позиции — 1 unit INWK = 256 fine units (128/256 → 32768/65536), зафиксировать в спеке.
