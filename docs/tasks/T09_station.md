# T09 — Станция Coriolis: blueprint и проекция (этап A)

**REVISION 1** (29.11.2026). Этап: после T08. Приёмка: `docs/tasks/T09_VERIFY.ps1`.
Корень: `C:\Users\Darlock\Desktop\Elit NEW\elite-rust`.
Эталон только для чтения: `..\elite-source-code-library-main` (кассетная версия, как в T01–T08).
Независимая модель: `docs/tasks/T09_gen_station.py`.

---

## 0. Факты

Источник данных — `library/common/main/variable/ship_coriolis.asm` (блок `SHIP_CORIOLIS`,
кассетная ветка `_CASSETTE_VERSION`). Все числа ниже прочитаны из asm, не вычислены.

| Факт | Значение | Строки asm |
|---|---|---|
| Файл блюпринта | `library/common/main/variable/ship_coriolis.asm` | — |
| Вершин | 16 (`EQUB 96`, 96 / 6) | :33 |
| Рёбер | 28 (`EQUB 28`) | :34 |
| Нормалей (граней) | 14 (`EQUB 56`, 56 / 4) | :36 |
| Visibility distance | 120 | :37 |
| Max. energy | 240 | :38 |
| Targetable area | 160 * 160 = 25600 | :17 |
| Max. speed | 0 | :39 |
| Normals are scaled by | 2^0 = 1 | :44 |
| Max. canisters on demise | 0 | :16 |
| Gun vertex | 0 | :27 |
| Explosion count | 12 (`(4 * n) + 6 = 54`) | :29 |
| Bounty | 0 | :35 |
| Max. edge count (кассета) | 85 → (85 - 1) / 4 = 21 | :23 |
| Laser power / missiles | 0 / 6 | :45–46 |

Примечания к фактам:

- «Max. edge count = 21» — это лимит буфера линий на кадр, а не длина таблицы
  рёбер: в таблице 28 рёбер, одновременно видимых меньше (в 9 сценах T06 —
  максимум 16, см. §3).
- Байт масштаба нормалей в asm равен 0, т.е. `2^0 = 1`: нормали хранятся в
  единичном масштабе. В API (§2) это эффективный множитель `CORIOLIS_NORMAL_SCALE = 1`
  (см. UNKNOWN в §6).
- Байт `visibility` (120) и `max. energy` (240) — поля заголовка блюпринта; в
  проекции T09-A они не участвуют (порог видимости по расстоянию — DEVIATION T06-1).

Правила этапа (те же, что в T06/T07):

1. Только `std`; внешних крейтов нет.
2. В `crates/elite_core/src` и `crates/elite_app/src` нет `f32`/`f64` и `unsafe`
   (в том числе в комментариях).
3. Данные Coriolis берутся ТОЛЬКО из §1 этой спеки, а спека — из
   `variable/ship_coriolis.asm`. Менять значения нельзя.
4. Ожидаемые числа для тестов берутся ТОЛЬКО из фикстуры, сгенерированной
   `docs/tasks/T09_gen_station.py` (§4). Фикстуру нельзя править руками.
5. Поведение `elite_app` без аргументов, а также режимы `--play`, `--demo`,
   `--scene`, `--flight`, `--voice`, `--help` не меняются.
6. Правки существующих файлов (`ships.rs`, `render.rs`, `main.rs`, `lib.rs`) —
   только точечный `edit` с точным `old_string`; файлы целиком не перезаписывать.

---

## 1. Данные Coriolis (точно из asm)

Блоки `SHIP_CORIOLIS_VERTICES` (:48–66), `SHIP_CORIOLIS_EDGES` (:68–98),
`SHIP_CORIOLIS_FACES` (:100–116). Значения переписаны из asm без изменений.

### 1.1. Вершины — 16 строк

```text
      \    x,    y,    z, face1, face2, face3, face4, visibility
 VERTEX  160,    0,  160,     0,      1,    2,     6,         31    \ Vertex 0
 VERTEX    0,  160,  160,     0,      2,    3,     8,         31    \ Vertex 1
 VERTEX -160,    0,  160,     0,      3,    4,     7,         31    \ Vertex 2
 VERTEX    0, -160,  160,     0,      1,    4,     5,         31    \ Vertex 3
 VERTEX  160, -160,    0,     1,      5,    6,    10,         31    \ Vertex 4
 VERTEX  160,  160,    0,     2,      6,    8,    11,         31    \ Vertex 5
 VERTEX -160,  160,    0,     3,      7,    8,    12,         31    \ Vertex 6
 VERTEX -160, -160,    0,     4,      5,    7,     9,         31    \ Vertex 7
 VERTEX  160,    0, -160,     6,     10,   11,    13,         31    \ Vertex 8
 VERTEX    0,  160, -160,     8,     11,   12,    13,         31    \ Vertex 9
 VERTEX -160,    0, -160,     7,      9,   12,    13,         31    \ Vertex 10
 VERTEX    0, -160, -160,     5,      9,   10,    13,         31    \ Vertex 11
 VERTEX   10,  -30,  160,     0,      0,    0,     0,         30    \ Vertex 12
 VERTEX   10,   30,  160,     0,      0,    0,     0,         30    \ Vertex 13
 VERTEX  -10,   30,  160,     0,      0,    0,     0,         30    \ Vertex 14
 VERTEX  -10,  -30,  160,     0,      0,    0,     0,         30    \ Vertex 15
```

### 1.2. Рёбра — 28 строк

```text
    \ vertex1, vertex2, face1, face2, visibility
 EDGE       0,       3,     0,     1,         31    \ Edge 0
 EDGE       0,       1,     0,     2,         31    \ Edge 1
 EDGE       1,       2,     0,     3,         31    \ Edge 2
 EDGE       2,       3,     0,     4,         31    \ Edge 3
 EDGE       3,       4,     1,     5,         31    \ Edge 4
 EDGE       0,       4,     1,     6,         31    \ Edge 5
 EDGE       0,       5,     2,     6,         31    \ Edge 6
 EDGE       5,       1,     2,     8,         31    \ Edge 7
 EDGE       1,       6,     3,     8,         31    \ Edge 8
 EDGE       2,       6,     3,     7,         31    \ Edge 9
 EDGE       2,       7,     4,     7,         31    \ Edge 10
 EDGE       3,       7,     4,     5,         31    \ Edge 11
 EDGE       8,      11,    10,    13,         31    \ Edge 12
 EDGE       8,       9,    11,    13,         31    \ Edge 13
 EDGE       9,      10,    12,    13,         31    \ Edge 14
 EDGE      10,      11,     9,    13,         31    \ Edge 15
 EDGE       4,      11,     5,    10,         31    \ Edge 16
 EDGE       4,       8,     6,    10,         31    \ Edge 17
 EDGE       5,       8,     6,    11,         31    \ Edge 18
 EDGE       5,       9,     8,    11,         31    \ Edge 19
 EDGE       6,       9,     8,    12,         31    \ Edge 20
 EDGE       6,      10,     7,    12,         31    \ Edge 21
 EDGE       7,      10,     7,     9,         31    \ Edge 22
 EDGE       7,      11,     5,     9,         31    \ Edge 23
 EDGE      12,      13,     0,     0,         30    \ Edge 24
 EDGE      13,      14,     0,     0,         30    \ Edge 25
 EDGE      14,      15,     0,     0,         30    \ Edge 26
 EDGE      15,      12,     0,     0,         30    \ Edge 27
```

### 1.3. Нормали — 14 строк

```text
    \ normal_x, normal_y, normal_z, visibility
 FACE        0,        0,      160,         31      \ Face 0
 FACE      107,     -107,      107,         31      \ Face 1
 FACE      107,      107,      107,         31      \ Face 2
 FACE     -107,      107,      107,         31      \ Face 3
 FACE     -107,     -107,      107,         31      \ Face 4
 FACE        0,     -160,        0,         31      \ Face 5
 FACE      160,        0,        0,         31      \ Face 6
 FACE     -160,        0,        0,         31      \ Face 7
 FACE        0,      160,        0,         31      \ Face 8
 FACE     -107,     -107,     -107,         31      \ Face 9
 FACE      107,     -107,     -107,         31      \ Face 10
 FACE      107,      107,     -107,         31      \ Face 11
 FACE     -107,      107,     -107,         31      \ Face 12
 FACE        0,        0,     -160,         31      \ Face 13
```

### 1.4. Соответствие строкам Rust

Одна строка asm — один элемент таблицы:

- `ShipVertex { x, y, z, faces: [face1, face2, face3, face4], visibility }`;
- `ShipEdge { from: vertex1, to: vertex2, faces: [face1, face2], visibility }`;
- `ShipFace { normal_x, normal_y, normal_z, visibility }`.

### 1.5. Пояснения к данным

- Вершины 12–15 — стыковочный слот на передней грани (face 0): `(10, ±30, 160)`,
  `(-10, ±30, 160)`, все четыре имеют `faces = (0, 0, 0, 0)` и `visibility = 30`.
  Так как других граней у них нет, back-face тест face 0 управляет и ими.
- Рёбра 24–27 — контур слота: `12–13`, `13–14`, `14–15`, `15–12`, у всех
  `faces = (0, 0)` и `visibility = 30`. По правилу видимости ребра
  (`visible = face[f1] || face[f2]`) ребро 24–27 видно тогда и только тогда,
  когда видна грань 0.
- 12 основных вершин (0–11) образуют кубооктаэдр: 6 квадратных граней
  (0, 5, 6, 7, 8, 13) и 8 треугольных (1–4 спереди, 9–12 сзади); 28 рёбер =
  24 ребра кубооктаэдра + 4 ребра слота.
- Все нормали направлены наружу: скалярное произведение нормали на центроид
  вершин, ссылающихся на грань, положительно (§5, тест 7). Для face 0 центроид
  включает и вершины слота 12–15, поэтому равен `(0, 0, 160)`.

---

## 2. API

### 2.1. `crates/elite_core/src/ships.rs` (уже есть, обобщение T06)

T09 не переделывает `ships.rs`: обобщение по срезам уже в репозитории, менять
его не нужно (кроме точечных правок, если они понадобятся).

```rust
pub struct ShipBlueprint {
    pub vertices: &'static [ShipVertex],
    pub edges: &'static [ShipEdge],
    pub faces: &'static [ShipFace],
    pub normal_scale: u8,
}
pub type ScreenPoint = (i32, i32);
pub type ProjectedEdge = (u8, ScreenPoint, ScreenPoint);
pub struct ProjectedShape {
    pub cull: Option<CullReason>,
    pub faces: Vec<bool>,
    pub vertices: Vec<ScreenPoint>,
    pub edges: Vec<ProjectedEdge>,
}
pub fn project_shape(shape: &ShipBlueprint, pose: &ShipPose) -> ProjectedShape;
pub fn project_ship(shape: &ShipBlueprint, pose: &ShipPose) -> ShipProjection; // прежний Viper-адаптер
```

- `ProjectedShape` — результат проекции фигуры любого размера: `cull` (причина
  отсечения всего объекта), `faces` (по флагу на грань), `vertices` (экранные
  координаты каждой вершины), `edges` (только видимые рёбра: индекс + концы).
  Длины `faces` и `vertices` равны длинам таблиц блюпринта.
- `project_shape` реализует тот же пайплайн, что T06 §4: отсечение центра
  (`Behind`/`Far`/`OutsideFovX`/`OutsideFovY`), поворот матрицей, `normalise_point`,
  экран `(128 + 256*x/z, 96 - 256*y/z)`, back-face по знаку `dot(n_w, centre)`,
  видимость ребра по двум граням. Погрешностей и float нет.
- `project_ship` остаётся Viper-совместимым: `assert_eq!` на 15 вершин и 7 граней,
  затем копирование в `ShipProjection { faces: [bool; 7], vertices: [(i32,i32); 15] }`.
  Станция через него НЕ проецируется.
- `scene_pose(name)`, `SCENE_NAMES` (9 имён), `Matrix3`/`IDENTITY`/`YAW_180`/
  `YAW_45`/`PITCH_MINUS_45`/`ROLL_90`, `normalise_point`, `tdiv` — используются как есть.

### 2.2. `crates/elite_core/src/station.rs` (новый)

```rust
pub const CORIOLIS_VERTICES: [ShipVertex; 16];
pub const CORIOLIS_EDGES: [ShipEdge; 28];
pub const CORIOLIS_FACES: [ShipFace; 14];
pub const CORIOLIS_NORMAL_SCALE: u8 = 1;
pub const STATION_VISIBILITY: u16 = 120;
pub const STATION_ENERGY: u16 = 240;
pub const STATION_AREA: u32 = 160 * 160;
pub const STATION_SPEED: u8 = 0;
pub const STATION_VERTEX_COUNT: usize = 16;
pub const STATION_EDGE_COUNT: usize = 28;
pub const STATION_FACE_COUNT: usize = 14;
pub fn coriolis() -> ShipBlueprint;
```

- Таблицы — дословно §1; порядок элементов = порядок строк asm (индексы вершин,
  рёбер и граней в тестах и фикстуре совпадают с asm).
- `CORIOLIS_NORMAL_SCALE = 1` — эффективный множитель нормалей: asm хранит байт 0
  (`2^0 = 1`), т.е. нормали уже в единичном масштабе. `coriolis()` заполняет
  `normal_scale` этой константой; проекция поле не читает.
- `STATION_VISIBILITY`/`STATION_ENERGY`/`STATION_AREA`/`STATION_SPEED` — поля
  заголовка блюпринта из §0; в проекции T09-A не участвуют, но обязаны быть
  доступны и проверяются тестом.
- `STATION_VERTEX_COUNT`/`STATION_EDGE_COUNT`/`STATION_FACE_COUNT` (16/28/14) —
  те же числа, что длины таблиц; используются в отчёте (`edges N/28`) и тестах.
- `coriolis()` собирает `ShipBlueprint` из срезов `&CORIOLIS_*` и константы
  масштаба; повторные вызовы дают одинаковый результат.
- В `crates/elite_core/src/lib.rs` добавляется `pub mod station;` (рядом с
  существующими модулями, без перестановок).

---

## 3. CLI

Отчёт станции строится в `crates/elite_app/src/render.rs` (рядом с `scene_report`):

```rust
pub fn station_report(name: &str) -> Option<String>; // None — неизвестное имя
pub fn station_lines() -> Vec<String>;               // 9 отчётов + STATUS (10 строк)
```

`crates/elite_app/src/main.rs`: новая ветка `Some("--station" | "station") =>
run_station_mode(args.get(1).map(String::as_str))`. Справка `--help` дополняется
строкой про `--station`.

Формат одной строки (ровно как `scene_report`, но с префиксом `station` и
знаменателем 28):

```
station <name>: visible|hidden(<reason>), faces <f1,f2,...|none>, edges <N>/28
```

- `<reason>` — те же метки, что T06: `behind`, `far`, `outside_fov_x`,
  `outside_fov_y`; при `cull == None` печатается `visible`.
- `faces` — индексы видимых граней по возрастанию через запятую без пробелов,
  либо `none`.
- `edges` — число видимых рёбер (элементов `ProjectedShape::edges`) из 28.

Поведение:

1. `elite_app --station` без имени: 9 строк в порядке `SCENE_NAMES`, затем
   `STATUS: t09-station-ok`; exit 0. Итого 10 строк.
2. `elite_app --station <name>`: одна строка отчёта; exit 0.
3. `elite_app --station <unknown>`: в stderr `No such station scene: <name>` и
   `Known scenes: front, rear, near, side, outside_fov_x, far, behind, yaw_45,
   pitch_minus_45`; exit 2.
4. `elite_app --scene <name>` (Viper) не меняется: тот же формат `scene ... edges
   N/20`, те же 9 сцен, те же коды возврата.
5. Без аргументов и остальные режимы не меняются.

Сцены — те же 9 poses T06 (`scene_pose`), новых сцен нет. Ожидаемые значения
(из фикстуры §4; проверяются смысловые строки):

| Сцена | cull | Видимые грани | Рёбер |
|---|---|---|---|
| `front` | visible | 0,1,2,3,4 | 16/28 |
| `rear` | visible | 9,10,11,12,13 | 12/28 |
| `near` | visible | 0,1,2,3,4 | 16/28 |
| `side` | visible | 7,9,10,11,12,13 | 14/28 |
| `outside_fov_x` | outside_fov_x | none | 0/28 |
| `far` | far | none | 0/28 |
| `behind` | behind | none | 0/28 |
| `yaw_45` | visible | 6,10,11,13 | 10/28 |
| `pitch_minus_45` | visible | 8,11,12,13 | 10/28 |

Примеры строк (точные, из фикстуры):

```
station front: visible, faces 0,1,2,3,4, edges 16/28
station side: visible, faces 7,9,10,11,12,13, edges 14/28
station far: hidden(far), faces none, edges 0/28
```

---

## 4. Фикстура

`docs/tasks/T09_gen_station.py` — независимая Python-модель (Rust-код не читает).
Она:

1. Парсит `ship_coriolis.asm` регулярными выражениями по трём блокам
   (`SHIP_CORIOLIS_VERTICES`, `SHIP_CORIOLIS_EDGES`, `SHIP_CORIOLIS_FACES`) и
   проверяет: 16/28/14 строк, индексы вершин/граней в диапазоне, `visibility`
   в `0..=31`.
2. Повторяет модель T06 §4: те же 9 poses (`front`, `rear`, `near`, `side`,
   `outside_fov_x`, `far`, `behind`, `yaw_45`, `pitch_minus_45`), поворот
   `(m·v) >> 8`, `normalise_point` (сдвиги до 8-битных компонент, `z >= 4`),
   экран `128/96`, отсечение центра, back-face по знаку `dot(n_w, centre)`,
   видимость ребра `face[f1] || face[f2]`.
3. Печатает `crates/elite_core/tests/data/coriolis_projection_expected.rs`:

```rust
pub struct ExpectedScene {
    pub name: &'static str,
    pub visible: bool,
    pub cull: &'static str,          // "visible","behind","far","outside_fov_x","outside_fov_y"
    pub faces: [bool; 14],
    pub vertices: [(i32, i32); 16],
    pub edges: &'static [(u8, i32, i32, i32, i32)],
}
pub const CORIOLIS_SCENES: &[ExpectedScene];
```

Запуск:

```
python docs\tasks\T09_gen_station.py            # (пере)записать фикстуру
python docs\tasks\T09_gen_station.py --check    # сверить с записанной, exit 1 при расхождении
```

Правила: фикстуру генерирует только скрипт; править руками запрещено. При
расхождении `--check` печатает `FIXTURE MISMATCH` и завершается с кодом 1.
В репозитории фикстура уже сгенерирована (9 сцен); после изменения генератора
или данных её нужно перегенерировать тем же скриптом.

Тесты подключают фикстуру так же, как T07:

```rust
#[rustfmt::skip]
#[path = "data/coriolis_projection_expected.rs"]
mod expected;
```

---

## 5. Тесты (минимум)

`crates/elite_core/tests/station_geometry.rs` — не менее 8 тестов:

1. **Количества и константы.** `CORIOLIS_VERTICES.len() == 16`,
   `CORIOLIS_EDGES.len() == 28`, `CORIOLIS_FACES.len() == 14`;
   `STATION_VERTEX_COUNT == 16`, `STATION_EDGE_COUNT == 28`,
   `STATION_FACE_COUNT == 14`; у `coriolis()` длины срезов те же;
   `normal_scale == 1 == CORIOLIS_NORMAL_SCALE`;
   `STATION_VISIBILITY == 120`, `STATION_ENERGY == 240`,
   `STATION_AREA == 25600`, `STATION_SPEED == 0`.
2. **Якоря вершин.** Точные значения вершины 0 `(160, 0, 160, [0,1,2,6], 31)`,
   вершины 12 `(10, -30, 160, [0,0,0,0], 30)` и вершины 15
   `(-10, -30, 160, [0,0,0,0], 30)`.
3. **Якоря нормалей.** Точные значения face 0 `(0, 0, 160, 31)`,
   face 5 `(0, -160, 0, 31)`, face 13 `(0, 0, -160, 31)`.
4. **Индексы в диапазоне.** У всех рёбер `from < 16`, `to < 16`; `faces[0] < 14`,
   `faces[1] < 14`; у всех вершин каждый из 4 индексов граней `< 14`.
5. **Все вершины используются.** Каждая из 16 вершин встречается хотя бы в одном
   ребре (как `from` или `to`); вершин-сирот нет.
6. **Уникальные рёбра.** Все 28 неупорядоченных пар `{from, to}` различны
   (дублей нет).
7. **Нормали наружу.** Для всех 14 граней `dot(normal, face_centroid) > 0`
   (считается в `i32`/`i64`, без переполнения); центроид — по вершинам,
   ссылающимся на грань, включая вершины слота для face 0.
8. **9 сцен против фикстуры.** Для каждой сцены из `CORIOLIS_SCENES`:
   `project_shape(&coriolis(), &scene_pose(name).unwrap())` даёт `cull`
   (метка совпадает с полем `cull`, `visible` = `cull.is_none()`), `faces`,
   `vertices` и `edges` (индекс + оба конца) точно как в фикстуре.
9. **Viper-регрессия `project_ship`.** Для всех 9 сцен
   `project_ship(&viper(), &pose)` и `project_shape(&viper(), &pose)` дают
   одинаковые `cull`, `faces`, `vertices`, `edges`; размеры `ShipProjection`
   остаются 7 и 15 (адаптер не сломан обобщением).

Дополнительно (не заменяет пп. 1–9): статическая проверка, что в `station.rs`
нет float-обозначений и `unsafe`, выполняется приёмкой §7.

---

## 6. DEVIATION

1. **DEVIATION T09-A-1.** T09-A — только blueprint станции и её проекция
   (проволочный каркас, отчёты, фикстура). Полёта к станции, стыковки, вылета,
   вращения станции по времени и физики нет: это следующий этап **T09-B**
   (стыковка), в T09-A не реализуется.
2. **DEVIATION T09-A-2.** Стыковочный слот сохранён ровно как в asm: 4 вершины
   12–15 (`faces = 0,0,0,0`, `visibility = 30`) и 4 ребра 24–27
   (`faces = 0,0`, `visibility = 30`). Отдельной геометрии люка/проёма,
   нормалей слота и его анимации нет; слот рисуется как часть каркаса и виден
   тогда и только тогда, когда видна грань 0.
3. **DEVIATION T09-A-3.** Используются те же 9 poses T06 без новых сцен и без
   изменения `scene_pose`/`SCENE_NAMES`; отчёт станции отличается от Viper-отчёта
   только префиксом и знаменателем рёбер (28).
4. **DEVIATION T09-A-4.** `project_ship` остаётся Viper-совместимым адаптером
   (15 вершин / 7 граней, `assert_eq!` при другом размере). Станция проецируется
   только через `project_shape`; обобщение `ships.rs` не переписывается и
   поведение T06 не меняется.
5. **UNKNOWN (масштаб нормалей).** У Viper поле `normal_scale` хранит показатель
   степени (asm `EQUB 1`, т.е. `2^1`), у Coriolis в asm `EQUB 0` (`2^0 = 1`).
   В T09-A константа `CORIOLIS_NORMAL_SCALE = 1` — эффективный множитель, и
   `normal_scale` заполняется ею; на проекцию это не влияет, потому что
   `project_shape` поле не читает, а нормали берутся из таблицы как есть.
6. **UNKNOWN.** Не проверено на реальном 6502/эмуляторе; сверка — asm, модель
   T06 §4 и независимая Python-модель §4 этой спеки.

---

## 7. Приёмка

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T09_VERIFY.ps1"
```

Скрипт проверяет:

1. **Файлы.** `docs/tasks/T09_station.md`, `docs/tasks/T09_VERIFY.ps1`,
   `docs/tasks/T09_gen_station.py`, `crates/elite_core/src/station.rs`,
   `crates/elite_core/tests/station_geometry.rs`,
   `crates/elite_core/tests/data/coriolis_projection_expected.rs`,
   `crates/elite_app/src/render.rs`, `crates/elite_app/src/main.rs`.
2. **Clean.** В `crates/elite_core/src` и `crates/elite_app/src` нет `f32`/`f64`
   и `unsafe`; внешних крейтов в `Cargo.toml` нет.
3. **Сборка.** `cargo fmt --check`; `cargo check --all-targets`;
   `cargo clippy --all-targets --all-features -- -D warnings`.
4. **Тесты станции.** `cargo test -p elite_core --test station_geometry` —
   `test result: ok`, passed >= 8.
5. **Фикстура.** `python docs\tasks\T09_gen_station.py --check` — exit 0
   (фикстура совпадает с независимой моделью).
6. **Смысловые строки.**
   `elite_app --station front` → `station front: visible, faces 0,1,2,3,4, edges 16/28`;
   `elite_app --station side` → `station side: visible, faces 7,9,10,11,12,13, edges 14/28`;
   `elite_app --station far` → `station far: hidden(far), faces none, edges 0/28`;
   `elite_app --station` без имени — 10 строк, первая `station front: ...`,
   последняя `STATUS: t09-station-ok`, exit 0; неизвестная сцена — exit 2.
7. **Регрессии.** `T05_VERIFY.ps1`, `T06_VERIFY.ps1`, `T07_VERIFY.ps1`,
   `T08_VERIFY.ps1` — все шаги 0 (в частности, `--scene` и `project_ship`
   не изменились).
8. **Итог.** Только если все шаги дали exit 0, печатается `T09 ACCEPT` и
   скрипт завершается с кодом 0; иначе — `T09 REJECT` и код 1.
