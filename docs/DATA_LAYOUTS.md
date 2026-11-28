# DATA_LAYOUTS

Все пути — относительно `library/common/main/`, если не указано иное.
Порядок байтов — 6502 little-endian.

## `RAND` — состояние RNG

`variable/rand.asm:1-6`: `SKIP 4`. Четыре 8-битных байта `RAND`,
`RAND+1`, `RAND+2`, `RAND+3`. Смысл — feeder/main sequence DORND.
Начальное значение в стартовом командире — `EQUD &6C785349`, то есть байты
`49 53 78 6C` (см. `na_per_cent-na2_per_cent.asm`).

## `QQ15` — сиды выбранной системы

`variable/qq15.asm:1-6`: `SKIP 6` = три 16-битных seed:
`s0 = QQ15`, `s1 = QQ15+2`, `s2 = QQ15+4`.
Координаты: `x = QQ15+3` (`s1_hi`), `y = QQ15+1` (`s0_hi`).

## `QQ21` — сиды системы 0 текущей галактики

`variable/qq21.asm`: `SKIP 6`. Начальные значения галактики 0:
`s0=0x5A4A`, `s1=0x0248`, `s2=0xB753` (Tibedied).
Galactic hyperdrive делает `ROL` каждого байта на 1 (`ghy.asm:229-233`).

## Стартовый командир (`NA%`)

`variable/na_per_cent-na2_per_cent.asm`. Подтверждённые поля:

| Смещение | Поле | Значение | Строка |
|---|---|---|---|
| `#0` | mission status `TP` | 0 | `EQUB 0` |
| `#1` | `QQ0` — x текущей системы | 20 (Lave) | `EQUB 20` |
| `#2` | `QQ1` — y текущей системы | 173 (Lave) | `EQUB 173` |
| `#3-4` | `QQ21.s0` | `0x5A4A` | `EQUW &5A4A` |
| `#5-6` | `QQ21.s1` | `0x0248` | `EQUW &0248` |
| `#7-8` | `QQ21.s2` | `0xB753` | `EQUW &B753` |
| `#9-12` | `CASH` | 100 Cr (`0x000003E8`) | `EQUD &E8030000` |
| `#13` | `QQ14` — fuel | 70 | `EQUB 70` |

**НЕ ИЗУЧЕНО:** полный список полей `NA%` (cargo, equipment, legal status,
rating, checksums). Нельзя предполагать современную структуру сохранения.

## Рынок и трюм

`variable/qq23.asm`: 17 записей по 4 байта — `base_price`, `byte1`
(sign/unit/|factor|), `base_quantity`, `mask`.
`variable/qq20.asm`: `SKIP 17` — количество каждого товара в трюме.
`variable/avl.asm` (или общий `AVL`): 17 байт наличия; alien items всегда 0.
`variable/qq26.asm`: один случайный байт на визит в систему (из `DORND`).
`CASH` — `EQUD` в `na_per_cent-na2_per_cent.asm`, единицы — 0.1 Cr.
`CRGO` — вместимость + 2: 22 для 20 т, 37 для 35 т.

## Собственный save v1 (T03)

```
0  4  "ELRS"
4  1  version = 1
5  2  payload_len u16 LE
7  N  payload
7+N 4  FNV-1a u32 LE
```

Payload: `name_len` + name (1..7 ASCII), galaxy, system_x, system_y,
cash u32, fuel, cargo_capacity (20/35), 17 cargo amounts, 4 lasers,
missiles, legal_status, kills u16, equipment, save_count.
`payload_len = 37 + name_len` (38..44). Это **не** оригинальный `NA%`.

## Временные ячейки 6502

`P`, `Q`, `R`, `S`, `T`, `U`, `XX15..` — короткоживущие регистры/буферы.
Они не переносятся в Rust как глобальные переменные; в реализации используются
локальные значения и явные типы.