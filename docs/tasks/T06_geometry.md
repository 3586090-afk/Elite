# T06 — геометрия корабля Viper и проволочная (wireframe) проекция

**REVISION 2** (29.11.2026). Этап: после T05. Приёмка: `docs/tasks/T06_VERIFY.ps1`.
Корень: `C:\Users\Darlock\Desktop\Elit NEW\elite-rust`.
Эталон только для чтения: `..\elite-source-code-library-main` (кассетная версия, как в T01–T05).
Независимая эталонная модель: `docs/tasks/T06_gen_projection.py`.

---

## 0. Правила

1. Только `std`; внешних крейтов нет.
2. В `crates/elite_core/src` и `crates/elite_app/src` нет `f32`/`f64` и `unsafe`.
3. Данные Viper (вершины/рёбра/нормали) берутся ТОЛЬКО из §3 этой спеки, а спека — из
   `variable/ship_viper.asm`. Менять данные нельзя.
4. Ожидаемые числа для тестов берутся ТОЛЬКО из фикстуры, сгенерированной
   `docs/tasks/T06_gen_projection.py`. Фикстуру нельзя править руками под код.
5. Поведение `elite_app` без аргументов не меняется: строки `Lave: system 7` и
   `STATUS: core-online` обязаны остаться (их проверяют T01–T05 VERIFY).
6. Правки существующих файлов — только точечный `edit` с точным `old_string`,
   скопированным из прочитанного файла. Не перезаписывать файл целиком через `write`.
7. Слово `unsafe` и обозначения `f32`/`f64` нельзя писать даже в комментариях:
   приёмки T01–T06 ищут их текстом по файлам `src`. Формулируйте как
   «raw integer fields», «no floating point».

### 0.1. Почему WIP прошлого исполнителя не взят

`..\_parked\t06-wip` отвергнут как недостоверный (в репозиторий не переносится):

- вершины (`(0,0,100)`, `(30,0,0)`, …) не совпадают с `ship_viper.asm:78-92`;
- рёбра/грани выдуманы, грани заданы треугольниками `[a,b,c]`, что не соответствует
  формату blueprint (грань = нормаль + список вершин через поле `face1..face4`);
- нормали `(0,0,100)`/`(0,100,0)` не совпадают с эталонными `(0,32,0)`, `(-22,33,11)`, …;
- отсечение `z>=192`, `x>=z`, `y>=z` применено к каждой вершине, а в эталоне
  (`ll9_part_2_of_12.asm:22-51`) это отсечение ЦЕНТРА корабля;
- проекция `screen_height - y_projected` даёт `u32`-вычитание с паникой/подменой знака;
- ссылка на `tt22.asm` неверна: рисование корабля — `ll9_part_*.asm`, проекция — `proj.asm`.

Спека ниже описывает достоверную модель; код пишется заново.

---

## 1. Источники эталона

| Что | Файл, строки | Что берётся |
|---|---|---|
| Вершины, рёбра, нормали Viper | `library/common/main/variable/ship_viper.asm:75-127` | 15 вершин, 20 рёбер, 7 нормалей, байт масштаба нормалей 1 |
| Отсечение центра (45° FOV, z_hi ≥ 192) | `ll9_part_2_of_12.asm:22-51` | порядок и вид проверок |
| Фильтр по номерам граней у вершины | `ll9_part_6_of_12.asm:174-231` | вершина видна, если видна хотя бы одна из её 4 граней |
| Расчёт координат вершины (матрица, масштабирование) | `ll9_part_6_of_12.asm:262-418`, `ll9_part_7_of_12.asm:40-88` | поворот матрицей 3×3, сложение с центром, нормализация сдвигами, `z ≥ 4` |
| Проекция вершины на экран | `ll9_part_8_of_12.asm:40-297` | `#X + 256*x/z`, `#Y - 256*y/z` |
| Видимость грани (back-face culling) | `ll9_part_5_of_12.asm:12-476` | знак скалярного произведения нормали и направления на центр |
| Видимость ребра | `ll9_part_10_of_12.asm:77-143` | ребро видно, если видна грань 1 ИЛИ грань 2 |

Константы экрана: ширина 256, высота 192, центр `#X = 128`, `#Y = 96`
(`hfs2.asm:17`, `ll9_part_8_of_12.asm:112-135`, `proj.asm:30-36`).

---

## 2. Модель координат

- Все координаты, вершины и расстояния — целые в **fine units**: 1 fine unit = 1/256
  игровой единицы. Так в эталоне устроен младший байт 16-битных координат
  (`LL57`, `ll9_part_6_of_12.asm:262-418`).
- Центр корабля задаётся в fine units; `z_hi` центра = `centre.z >> 8`
  (для положительного z это старший байт).
- Матрица ориентации `Matrix3 = [[i16; 3]; 3]`, row-major; элемент = `256 * компонент
  единичного вектора`. Умножение: `v_world[i] = (Σ_j m[i][j] * v[j]) >> 8`
  (арифметический сдвиг вправо, т.е. деление на 256 с округлением вниз; Rust `>>`,
  Python `>>` — одинаково для отрицательных).
- Проекция: `offset_x = (256 * q.x) / q.z`, `offset_y = (256 * q.y) / q.z`,
  деление целочисленное **к нулю** (Rust `/`; в Python — функция `tdiv`, см. §6).
  Экран: `screen_x = 128 + offset_x`, `screen_y = 96 - offset_y`.

---

## 3. Данные Viper (неизменяемые)

`VERTEX x, y, z, face1, face2, face3, face4, visibility` (`ship_viper.asm:78-92`):

| # | x | y | z | faces | vis |
|---|---|---|---|---|---|
| 0 | 0 | 0 | 72 | 1,2,3,4 | 31 |
| 1 | 0 | 16 | 24 | 0,1,2,2 | 30 |
| 2 | 0 | -16 | 24 | 3,4,5,5 | 30 |
| 3 | 48 | 0 | -24 | 2,4,6,6 | 31 |
| 4 | -48 | 0 | -24 | 1,3,6,6 | 31 |
| 5 | 24 | -16 | -24 | 4,5,6,6 | 30 |
| 6 | -24 | -16 | -24 | 5,3,6,6 | 30 |
| 7 | 24 | 16 | -24 | 0,2,6,6 | 31 |
| 8 | -24 | 16 | -24 | 0,1,6,6 | 31 |
| 9 | -32 | 0 | -24 | 6,6,6,6 | 19 |
| 10 | 32 | 0 | -24 | 6,6,6,6 | 19 |
| 11 | 8 | 8 | -24 | 6,6,6,6 | 19 |
| 12 | -8 | 8 | -24 | 6,6,6,6 | 19 |
| 13 | -8 | -8 | -24 | 6,6,6,6 | 18 |
| 14 | 8 | -8 | -24 | 6,6,6,6 | 18 |

`EDGE vertex1, vertex2, face1, face2, visibility` (`ship_viper.asm:97-116`):

| # | v1 | v2 | f1 | f2 | vis |
|---|---|---|---|---|---|
| 0 | 0 | 3 | 2 | 4 | 31 |
| 1 | 0 | 1 | 1 | 2 | 30 |
| 2 | 0 | 2 | 3 | 4 | 30 |
| 3 | 0 | 4 | 1 | 3 | 31 |
| 4 | 1 | 7 | 0 | 2 | 30 |
| 5 | 1 | 8 | 0 | 1 | 30 |
| 6 | 2 | 5 | 4 | 5 | 30 |
| 7 | 2 | 6 | 3 | 5 | 30 |
| 8 | 7 | 8 | 0 | 6 | 31 |
| 9 | 5 | 6 | 5 | 6 | 30 |
| 10 | 4 | 8 | 1 | 6 | 31 |
| 11 | 4 | 6 | 3 | 6 | 30 |
| 12 | 3 | 7 | 2 | 6 | 31 |
| 13 | 3 | 5 | 6 | 4 | 30 |
| 14 | 9 | 12 | 6 | 6 | 19 |
| 15 | 9 | 13 | 6 | 6 | 18 |
| 16 | 10 | 11 | 6 | 6 | 19 |
| 17 | 10 | 14 | 6 | 6 | 18 |
| 18 | 11 | 14 | 6 | 6 | 16 |
| 19 | 12 | 13 | 6 | 6 | 16 |

`FACE normal_x, normal_y, normal_z, visibility` (`ship_viper.asm:121-127`);
масштаб нормалей `byte #18 = 1` (`ship_viper.asm:60`):

| # | nx | ny | nz | vis |
|---|---|---|---|---|
| 0 | 0 | 32 | 0 | 31 |
| 1 | -22 | 33 | 11 | 31 |
| 2 | 22 | 33 | 11 | 31 |
| 3 | -22 | -33 | 11 | 31 |
| 4 | 22 | -33 | 11 | 31 |
| 5 | 0 | -32 | 0 | 31 |
| 6 | 0 | 0 | -48 | 31 |

Проверка данных: нормаль каждой грани направлена НАРУЖУ — скалярное произведение
нормали на центроид вершин, ссылающихся на грань, положительно (§7, тест 4).

---

## 4. Пайплайн

### 4.1. Поза корабля (`ShipPose`)

`ShipPose { centre: [i32; 3], orientation: Matrix3 }` — центр в fine units,
матрица ориентации из §2.

Матрицы (row-major):

```
IDENTITY      = [[256,0,0],[0,256,0],[0,0,256]]
YAW_180       = [[-256,0,0],[0,256,0],[0,0,-256]]
YAW_45        = [[181,0,181],[0,256,0],[-181,0,181]]
PITCH_MINUS_45= [[256,0,0],[0,181,181],[0,-181,181]]
ROLL_90       = [[0,-256,0],[256,0,0],[0,0,256]]
```

### 4.2. Отсечение всего корабля по центру (ll9 part 2)

Проверки в указанном порядке, первая сработавшая — причина отсечения:

1. `centre.z <= 0` → `Behind`;
2. `(centre.z >> 8) >= 192` → `Far` (z_hi ≥ 192);
3. `abs(centre.x) >= centre.z` → `OutsideFovX` (|x| ≥ z, 45°);
4. `abs(centre.y) >= centre.z` → `OutsideFovY` (|y| ≥ z, 45°).

Если корабль отсечён: все грани невидимы, список рёбер пуст, координаты вершин
не вычисляются (но тесты могут видеть `None`).

### 4.3. Проекция вершины (ll9 parts 6–8)

Для каждой вершины `v` (fine units):

```
r[i] = (Σ_j m[i][j] * v[j]) >> 8
p[i] = centre[i] + r[i]
q = normalise(p)              // см. ниже
offset_x = tdiv(256 * q.x, q.z)   // деление к нулю
offset_y = tdiv(256 * q.y, q.z)
screen = (128 + offset_x, 96 - offset_y)
```

`normalise(p)`:

```
q = p
while max(|q.x|, |q.y|, |q.z|) > 255:   // в эталоне — сдвиги, пока старшие байты не 0
    q = (q.x >> 1, q.y >> 1, q.z >> 1) // арифметический сдвиг, не более 16 раз
if q.z < 4: q.z = 4                    // LL140, ll9_part_7_of_12.asm:60-66
```

### 4.4. Видимость грани (back-face culling, ll9 part 5)

```
n_w[i] = (Σ_j m[i][j] * n[j]) >> 8      // n — нормаль из §3 в системе корабля
dot = n_w.x*centre.x + n_w.y*centre.y + n_w.z*centre.z     // i64
visible = !culled && dot < 0
```

Обоснование знака: наблюдатель в начале координат; вектор от грани к наблюдателю
≈ `-centre`; грань видна, если нормаль наружу смотрит на наблюдателя:
`dot(n_w, -centre) > 0 ⇔ dot(n_w, centre) < 0`.

### 4.5. Видимость ребра (ll9 part 10)

`edge_visible = face_visible[f1] || face_visible[f2]`. Если видно — в кадр идёт
отрезок между экранными координатами вершин `from` и `to` (§4.3).

### 4.6. Детерминированные сцены (`SCENES`)

| Имя | centre (fine units) | orientation | ожидаемое поведение |
|---|---|---|---|
| `front` | (0, 0, 512) | YAW_180 | корабль носом к наблюдателю, видны грани 1–4 |
| `rear` | (0, 0, 512) | IDENTITY | нос от наблюдателя, видна грань 6 |
| `near` | (0, 0, 300) | YAW_180 | близко, крупно/часть линий за краем |
| `side` | (384, 0, 640) | IDENTITY | сбоку, |x| < z, кадр смещён |
| `outside_fov_x` | (640, 0, 640) | IDENTITY | |x| = z → отсечён `OutsideFovX` |
| `far` | (0, 0, 49152) | IDENTITY | z_hi = 192 → отсечён `Far` |
| `behind` | (0, 0, -500) | IDENTITY | отсечён `Behind` |
| `yaw_45` | (0, 0, 576) | YAW_45 | другая ориентация, видно 2–3 грани |
| `pitch_minus_45` | (0, 0, 512) | PITCH_MINUS_45 | видна верхняя грань 0 |

Точные числа для каждой сцены — только из фикстуры (§6).

---

## 5. API

### 5.1. `crates/elite_core/src/ships.rs`

```rust
pub struct ShipVertex { pub x: i16, pub y: i16, pub z: i16, pub faces: [u8; 4], pub visibility: u8 }
pub struct ShipEdge   { pub from: u8, pub to: u8, pub faces: [u8; 2], pub visibility: u8 }
pub struct ShipFace   { pub normal_x: i16, pub normal_y: i16, pub normal_z: i16, pub visibility: u8 }
pub struct ShipBlueprint {
    pub vertices: [ShipVertex; 15],
    pub edges: [ShipEdge; 20],
    pub faces: [ShipFace; 7],
    pub normal_scale: u8,
}
pub const VIPER_VERTICES: [ShipVertex; 15];
pub const VIPER_EDGES: [ShipEdge; 20];
pub const VIPER_FACES: [ShipFace; 7];
pub const VIPER_NORMAL_SCALE: u8 = 1;
pub fn viper() -> ShipBlueprint;
impl ShipBlueprint { pub fn face_centroid(&self, face: usize) -> (i32, i32, i32); }

pub type Matrix3 = [[i16; 3]; 3];
pub const IDENTITY: Matrix3;
pub const YAW_180: Matrix3;
pub const YAW_45: Matrix3;
pub const PITCH_MINUS_45: Matrix3;
pub const ROLL_90: Matrix3;

pub struct ShipPose { pub centre: [i32; 3], pub orientation: Matrix3 }
#[derive(PartialEq, Eq)] pub enum CullReason { Behind, Far, OutsideFovX, OutsideFovY }
pub struct ShipProjection {
    pub cull: Option<CullReason>,          // None = корабль рисуется
    pub faces: [bool; 7],
    pub vertices: [(i32, i32); 15],        // экранные координаты (считаются всегда)
    pub edges: Vec<(u8, (i32, i32), (i32, i32))>, // индекс ребра + концы
}
pub fn project_ship(shape: &ShipBlueprint, pose: &ShipPose) -> ShipProjection;
pub fn normalise_point(p: [i32; 3]) -> [i32; 3];   // §4.3
pub fn tdiv(a: i32, b: i32) -> i32;                // деление к нулю
pub fn scene_pose(name: &str) -> Option<ShipPose>;
pub const SCENE_NAMES: [&str; 9];
```

### 5.2. `crates/elite_app/src/render.rs`

```rust
pub struct Line { pub x1: i32, pub y1: i32, pub x2: i32, pub y2: i32 }
pub struct Wireframe { pub visible: bool, pub faces: [bool; 7], pub lines: Vec<Line> }
pub fn render_ship(shape: &elite_core::ships::ShipBlueprint, pose: &elite_core::ships::ShipPose) -> Wireframe;
pub fn render_scene(name: &str) -> Option<Wireframe>;
pub fn scene_report(name: &str) -> Option<String>;  // см. §7 тест 8
```

Отчёт `scene_report` (одна строка + список), формат:

```
scene <name>: visible|hidden(<reason>), faces <f1,f2,...|none>, edges <видимых>/20
```

`elite_app --scene <name>` печатает `scene_report`; без аргументов поведение прежнее.

---

## 6. Независимая фикстура

`docs/tasks/T06_gen_projection.py` — независимая Python-модель (не читает Rust-код).
Она повторяет §3–§4 и печатает Rust-файл:

```
python docs\tasks\T06_gen_projection.py            # пишет фикстуру
python docs\tasks\T06_gen_projection.py --check    # сверяет с уже записанной, exit 1 при расхождении
```

Фикстура: `crates/elite_core/tests/data/viper_projection_expected.rs`

```rust
pub struct ExpectedScene {
    pub name: &'static str,
    pub visible: bool,
    pub cull: &'static str,          // "visible","behind","far","outside_fov_x","outside_fov_y"
    pub faces: [bool; 7],
    pub vertices: [(i32, i32); 15],
    pub edges: &'static [(u8, i32, i32, i32, i32)],
}
pub const VIPER_SCENES: &[ExpectedScene];
```

Фикстуру генерирует только скрипт; править руками запрещено (T06_VERIFY это проверяет
повторной генерацией и сравнением байтов).

---

## 7. Тесты (минимум)

`crates/elite_core/tests/ship_geometry.rs`:

1. количества 15/20/7, `normal_scale == 1`;
2. точные значения всех вершин и нормалей (§3);
3. валидность индексов рёбер/граней;
4. нормали наружу: `dot(normal, face_centroid) > 0` для всех 7 граней;
5. у каждой грани ≥ 3 вершины, ссылающиеся на неё;
6. `normalise_point` и `tdiv`: несколько случаев, включая отрицательные и `|q| > 255`;
7. все сцены из фикстуры: `cull`, `faces`, `vertices`, `edges` совпадают точно;
8. границы сцен: `front` — ровно грани 1–4 и 0 отсечённых; `rear` — ровно грань 6;
   `outside_fov_x`/`far`/`behind` — отсечены с нужной причиной;
9. ребро 14–19 имеет `f1 == f2 == 6` и потому видно тогда и только тогда, когда видна
   грань 6 (проверить на `rear`/`front`).

`crates/elite_app/tests/render_scenes.rs`:

10. `render_scene` для всех 9 сцен: число линий и их координаты совпадают с фикстурой
    (линия = рёбра из `edges`, концы — из `vertices`);
11. `scene_report("front")` содержит `faces 1,2,3,4` и `edges` = числу рёбер фикстуры;
12. `render_scene("far")` → `visible == false`, `lines.is_empty()`, отчёт содержит `far`;
13. `elite_app --scene front` (в `demo_and_cli.rs`) печатает строку отчёта и exit 0.

---

## 8. DEVIATION / UNKNOWN

1. **DEVIATION T06-1.** Байты `visibility` (у вершин/рёбер/граней) хранятся в данных,
   но порог видимости по расстоянию не применяется: T06 рисует все геометрически
   видимые рёбра, как в постановке задачи. В эталоне (`ll9_part_2_of_12.asm:67-112`,
   `ll9_part_5_of_12.asm:139-177`, `ll9_part_6_of_12.asm:166-172`) они отсекают
   далёкие элементы.
2. **DEVIATION T06-2.** Нет бит-в-бит повтора 6502-арифметики: эталон нормализует
   вектор сдвигами до 8-битных старших байтов и умножает через `FMLTU` (A*Q/256),
   здесь — та же математика на `i32`, но без промежуточных 8-битных переполнений и
   без `LL28`-округлений. Погрешность — единицы младшего разряда; ожидаемые числа
   берутся из Python-модели, а не из 6502.
3. **DEVIATION T06-3.** Отсечение линий по экрану (`LL145`/`LL147`) не реализовано:
   линии могут выходить за 0..255 (сцена `side`, `near`). Координаты — «расширенные
   экранные», как `K3`/`K4` в `proj.asm`.
4. **DEVIATION T06-4.** Точный тест видимости грани в эталоне использует
   `normal + dot` и знак произведения (`ll9_part_5_of_12.asm:361-463`); здесь
   эквивалентный по смыслу знак `dot(n_w, centre)`. При почти нулевом `dot`
   (грань строго в профиль) результаты могут отличаться; в сценах таких граней нет.
5. **UNKNOWN.** Не проверено на реальном 6502/эмуляторе; сверка — Python-модель и
   комментарии эталона.
6. **Не входит в T06:** полёт, вращение корабля по управлению, отрисовка пикселей,
   `SHPPT` (корабль точкой), взрывы, лазеры, масштаб `SHIP_VIPER` для других
   кораблей, текстуры/цвет.

---

## 9. Приёмка

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T06_VERIFY.ps1"
```

Скрипт проверяет: наличие файлов; отсутствие float/unsafe/внешних крейтов;
`cargo fmt --check`; `cargo check --all-targets`; `cargo test -p elite_core --test
ship_geometry`; `cargo test -p elite_app`; `cargo clippy` для обоих крейтов с
`-D warnings`; сверку фикстуры с независимой Python-моделью; смысловые строки
`--scene front`/`--scene far`; регрессию `T04_VERIFY.ps1` (внутри T01–T03) и
`T05_VERIFY.ps1`. Итог: `T06 ACCEPT` и exit 0 только если все шаги 0.