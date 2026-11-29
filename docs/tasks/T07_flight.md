# T07 — Полёт: углы управления, поворот, нормализация, скорость и движение

**REVISION 1** (29.11.2026). Этап: после T06. Приёмка: `docs/tasks/T07_VERIFY.ps1`.
Корень: `C:\Users\Darlock\Desktop\Elit NEW\elite-rust`.
Эталон только для чтения: `..\elite-source-code-library-main` (кассетная версия).
Независимая модель: `docs/tasks/T07_gen_flight.py`.

---

## 0. Правила (те же, что в T06)

1. Только `std`; внешних крейтов нет. 2. В `crates/elite_core/src` и
`crates/elite_app/src` нет `f32`/`f64` и `unsafe`. 3. Ожидаемые числа — только из
фикстуры `crates/elite_core/tests/data/flight_expected.rs`. 4. Поведение
`elite_app` без аргументов не меняется. 5. Правки существующих файлов — только
точечный `edit`; файлы целиком не перезаписывать. 6. Слова `unsafe`, `f32`,
`f64` не писать даже в комментариях.

## 1. Источники эталона

| Что | Файл, строки | Что берётся |
|---|---|---|
| Углы alpha/beta из JSTX/JSTY | `main_flight_loop_part_2_of_16.asm:107-366` | формулы §2.2 |
| Шаг ручки/клавиш ±7 (roll), ±14 (pitch) | `dokey.asm:906-937` | `ROLL_STEP = 7`, `PITCH_STEP = 14` |
| Поворот ориентации (MVS4) | `mvs4.asm:37-141` | формулы §2.3 |
| Нормализация вектора (NORM) | `norm.asm:46-191` | §2.4 |
| Скорость и ускорение (MVEIT 4) | `mveit_part_4_of_9.asm:21-62` | §2.5 |
| Движение вперёд (MVEIT 3) | `mveit_part_3_of_9.asm:22-95` | §2.6 |
| A*Q/256 (FMLTU) | `fmltu.asm:43-100` | усечение вниз |

**Единицы.** INWK хранит вектор ориентации как 16-битное число, где `1.0` =
`96 * 256 = 24576` (`nosev_z_hi = 96` ставит ZINF/dokey). Все компоненты в T07 —
`i32` в тех же fine units: `1.0 = 24576`. `hi(v) = tdiv(v, 256)` (для `1.0` даёт `96`).
`tdiv` — целочисленное деление к нулю (уже есть в `elite_core::ships`).

## 2. Модель

### 2.1. Состояние

```
Orientation { nose: [i32;3], roof: [i32;3], side: [i32;3] }   // 1.0 = 24576
FlightState { orientation, position: [i32;3], speed: u8 }     // position в fine units
```

`Orientation::front()` — стартовая поза «лицом к наблюдателю» из T06 (сцена
`front`, `YAW_180`): `nose = [0,0,-24576]`, `roof = [0,24576,0]`,
`side = [-24576,0,0]`.

### 2.2. Углы управления

`roll_rate`, `pitch_rate` — знаковые `i32` (`JSTX/JSTY` минус 128), диапазон
`-127..=127`. `sign(x)` = `-1/0/+1`.

```
alpha_mag = |roll_rate| / 8,   если |roll_rate| < 32
          = |roll_rate| / 4,   иначе
alpha     = -sign(roll_rate) * alpha_mag

a         = (|pitch_rate| + 4) / 16
beta_mag  = a / 2, если a < 3, иначе a
beta      = sign(pitch_rate) * beta_mag
```

`/` — tdiv. Диапазоны: `alpha` ∈ `-31..=31`, `beta` ∈ `-8..=8`.

### 2.3. Поворот (MVS4), для каждого из nose/roof/side:

```
v1 -= alpha * hi(v0)      // hi — ДО изменения v0
v0 += alpha * hi(v1)      // hi — ПОСЛЕ первой строки
v1 -= beta  * hi(v2)
v2 += beta  * hi(v1)      // hi — ПОСЛЕ третьей строки
```

Порядок строк строго такой (как в `mvs4.asm`: сначала пара alpha, затем beta).

### 2.4. Нормализация (NORM), отдельно для каждого вектора:

```
len = isqrt(x*x + y*y + z*z)   // i64, целый квадратный корень вниз
v[i] = tdiv(v[i] * 24576, len) // len != 0 гарантирован при 1.0 = 24576
```

### 2.5. Скорость

`accelerate(accel: i32)`: `speed = clamp(speed + accel, 0, VIPER_MAX_SPEED)`.
`VIPER_MAX_SPEED: u8 = 32` (`ship_viper.asm`, байт #15 блюпринта).

### 2.6. Движение вперёд (MVEIT 3)

```
для каждой оси i:
    h = hi(nose[i])                       // -96..=96
    r = (|h| * speed * 4) / 256           // FMLTU: A*Q/256, усечение вниз
    position[i] += sign(h) * r
```

### 2.7. Тик

`FlightState::tick(roll_rate, pitch_rate, accel)` строго в порядке:
1) `accelerate(accel)`; 2) `(alpha, beta) = alpha_beta(...)`;
3) `orientation.pitch_roll(alpha, beta)`; 4) `orientation.normalise()`;
5) `advance()` по §2.6.

### 2.8. Матрица для проекции

`Orientation::matrix() -> Matrix3` (тип из `elite_core::ships`):
строки `[side, roof, nose]`, элемент `m[i][j] = tdiv(v[i][j], 96)` (1.0 = 24576 →
256). Для `front()` матрица равна `YAW_180`.

## 3. API

`crates/elite_core/src/flight.rs`, `pub mod flight;` в `lib.rs`:

```rust
pub struct Orientation { pub nose: [i32;3], pub roof: [i32;3], pub side: [i32;3] }
impl Orientation {
    pub fn front() -> Self;
    pub fn matrix(&self) -> crate::ships::Matrix3;
    pub fn pitch_roll(&mut self, alpha: i32, beta: i32);
    pub fn normalise(&mut self);
}
pub fn alpha_beta(roll_rate: i32, pitch_rate: i32) -> (i32, i32);
pub fn isqrt(value: i64) -> i64;              // целый корень вниз, value >= 0
pub struct FlightState { pub orientation: Orientation, pub position: [i32;3], pub speed: u8 }
impl FlightState {
    pub fn new_front() -> Self;               // front(), position [0,0,0], speed 0
    pub fn accelerate(&mut self, accel: i32);
    pub fn advance(&mut self);                // по §2.6
    pub fn tick(&mut self, roll_rate: i32, pitch_rate: i32, accel: i32);
}
pub const VIPER_MAX_SPEED: u8 = 32;
pub const ROLL_STEP: i32 = 7;
pub const PITCH_STEP: i32 = 14;
```

## 4. Демо `elite_app --flight`

Новый `crates/elite_app/src/flight_demo.rs` с фиксированным сценарием SCRIPT
(та же таблица, что в фикстуре, §5) и печатью по строке на тик:

```
tick N: speed S, x X, y Y, z Z, alpha A, beta B
```

(ровно в этом порядке, `N` с нуля). Последняя строка — `STATUS: t07-flight-ok`.
`main.rs`: ветка `Some("--flight" | "flight")`; без аргументов, `--play`,
`--demo`, `--help`, `--scene` — без изменений. SCRIPT задаётся в коде
(8 тиков): `[(0,0,20),(0,0,20),(0,0,0),(0,0,0),(7,0,0),(0,14,0),(-7,0,0),(0,-14,0)]`.

## 5. Независимая фикстура

`docs/tasks/T07_gen_flight.py` (не читает Rust) повторяет §2 и печатает
`crates/elite_core/tests/data/flight_expected.rs`:

```rust
pub struct ExpectedTick {
    pub speed: u8,
    pub position: [i32; 3],
    pub nose: [i32; 3],
    pub roof: [i32; 3],
    pub side: [i32; 3],
    pub alpha: i32,
    pub beta: i32,
}
pub const SCRIPT: [(i32, i32, i32); 8] = [ ... ];   // roll, pitch, accel
pub const EXPECTED: [ExpectedTick; 8] = [ ... ];    // состояние ПОСЛЕ тика
```

Запуск: `python docs\tasks\T07_gen_flight.py` (пишет фикстуру),
`python docs\tasks\T07_gen_flight.py --check` (сверяет, exit 1 при расхождении).

## 6. Тесты (минимум)

`crates/elite_core/tests/flight_fixtures.rs` (>= 8, фикстура подключается через
`#[rustfmt::skip] #[path = "data/flight_expected.rs"] mod expected;`):

1. `alpha_beta`: 0/±7/±14/±31/±127 — точные значения из фикстуры;
2. `isqrt`: 0, 1, 2, 3, 4, 24576², неквадраты;
3. `pitch_roll` на `front()` с alpha=7: точные компоненты из фикстуры;
4. `normalise` сохраняет длину 24576 (±0 — точное равенство);
5. весь SCRIPT: для каждого тика speed/position/alpha/beta и все 9 компонент
   ориентации совпадают с EXPECTED;
6. `matrix()` для `front()` == `YAW_180`; для состояния после тика — совпадает
   с фикстурой покомпонентно;
7. скорость: clamp снизу 0 и сверху 32;
8. `advance` при speed 0 не меняет позицию; при nose не по оси — меняет только
   нужные оси.

`crates/elite_app/tests/flight_demo.rs` (>= 2): `--flight` печатает 8 строк +
`STATUS: t07-flight-ok`; первая/последняя строки равны значениям фикстуры;
`--flight` не ломает `--scene`.

## 7. DEVIATION / UNKNOWN

1. **DEVIATION T07-1.** Нет знаково-модульной арифметики 6502 и 8-битных
   переполнений: та же математика на `i32`; `MAD/ADD/MVT1` не эмулируются
   побайтово. Эталон — независимая Python-модель §2.
2. **DEVIATION T07-2.** Нет `cntr`-демпфирования JSTX/JSTY и буста `BUMP2/REDU2`
   (авто-центрирование ручки) — входные `roll_rate`/`pitch_rate` задаются
   напрямую; `ROLL_STEP`/`PITCH_STEP` даны как константы.
3. **DEVIATION T07-3.** Нет гравитации, 3D-движения других тел, стыковки,
   гиперпрыжка/боя; `position` не привязан к системе.
4. **UNKNOWN.** Не проверено на реальном 6502; сверка — формулы §2 и Python-модель.

## 8. Приёмка

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T07_VERIFY.ps1"
```

Проверяет: файлы; отсутствие float/unsafe/крейтов; `fmt --check`; `check`;
`test -p elite_core --test flight_fixtures` (>= 8); `test -p elite_app --test
flight_demo` (>= 2); `clippy -D warnings`; сверку фикстуры (`--check`);
смысловые строки `--flight` (первый и последний тик из фикстуры, `STATUS`);
регрессии T04/T05/T06. Итог: `T07 ACCEPT` и exit 0 только если все шаги 0.
