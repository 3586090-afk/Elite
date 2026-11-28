# NUMERIC_SEMANTICS

Все утверждения ниже относятся к BBC/6502 общей кодовой базе
`library/common/main/`. Реализация — `crates/elite_core/src/{rng,math,universe}.rs`.

## DORND

Источник: `subroutine/dornd.asm:41-57`, состояние `variable/rand.asm:1-4`.

Состояние — 4 байта `RAND, RAND+1, RAND+2, RAND+3`. Одна итерация:

```
a  = RAND
C1 = a >> 7
a2 = (a << 1) & 0xFF          // ROL A
s  = a2 + RAND+2 + C1         // ADC RAND+2, 9-битная сумма
RAND   = s & 0xFF
RAND+2 = a2
C2 = s > 0xFF
t  = RAND+1 + RAND+3 + C2     // ADC RAND+3, 9-битная сумма
RAND+1 = t & 0xFF
RAND+3 = old RAND+1
A = t & 0xFF; X = old RAND+1; C = t > 0xFF
```

**CONFIRMED:** входной флаг C не влияет: `ROL A` сразу перезаписывает его
битом 7 старого `RAND`. Поэтому `DORND2` (`CLC` + `DORND`) вырожден.

Проверка: 24 шага из seed `[0x49, 0x53, 0x78, 0x6C]` совпадают с
`DORND2_EXPECTED`; нулевое состояние — неподвижная точка.

## TT54 (twist)

Источник: `subroutine/tt54.asm:35-67`.

```
tmp = s0 + s1          // 16-бит, mod 65536
s0' = s1
s1' = s2
s2' = tmp + s1'        // = s0 + s1 + s2, mod 65536
```

`tmp` считается **до** перезаписи `s0`/`s1`. Реализация:
`wrapping_add` для 16-битных значений.

## TT20 (система)

Источник: `subroutine/tt20.asm:17-28`. Ровно четыре `TT54` на одну систему.
`TT111` вызывает `TT20` для каждой из 256 систем. Поэтому
`system_seeds(i) = TT54^(4*i)(GALAXY0_SEEDS)`.

## TT24 (данные системы)

Источник: `subroutine/tt24.asm:28-124`. Используются `s0_hi`, `s1_hi`, `s1_lo`.

```
economy    = s0_hi & 7
government = (s1_lo >> 3) & 7
if government == 0 || government == 1: economy |= 2
tech       = (economy ^ 7) + (s1_hi & 3) + ceil(government / 2)
population = (tech * 4 + economy + government + 1) & 0xFF
productivity = ((economy ^ 7) + 3) * (government + 4) * population * 8
```

**Детали 6502:**
- `ceil(g/2)` — это `LSR A` (C = bit 0), затем `ADC`, то есть
  `(g >> 1) + (g & 1)`.
- `tech * 4` — два `ASL A`; `population` складывается через `ADC`, поэтому
  сохраняется 8-битное усечение (на практике максимум 71).
- `productivity` считается двумя `MULTU` и тремя `ASL P`/`ROL A`, то есть
  усекается до 16 бит; максимум 62480.

## MULTU / SQUA2

Источник: `subroutine/multu.asm:16-25`, `subroutine/mu11.asm:20-144`,
`subroutine/squa2.asm:16-23`.

`MULTU` возвращает `(A P) = P * Q`; `SQUA2` — `(A P) = A * A`. Реализация —
обычное `u16`-умножение и разбиение на байты; shift-and-add `MU11` даёт тот же
результат.

## LL5

Источник: `subroutine/ll5.asm:17-93`. `Q = SQRT(R Q)`, `R` — старший байт,
`Q` — младший. Реализован точный целочисленный корень:
`s*s <= n < (s+1)*(s+1)` для `n = (R << 8) | Q`. Плавающая точка не
используется.

## Рынок

Источники: `qq23.asm`, `var.asm`, `gvl.asm`, `tt151.asm`, `tnpr.asm`,
`gcash.asm`, `lcash.asm`, `mcash.asm`, `tt219.asm`, `tt210.asm`.

- `delta = economy * |factor|` — 8 бит (`var`).
- `price = (base_price + (QQ26 & mask)) ± delta`, 8 бит (`TT151`;
  отрицательный factor вычитает, положительный прибавляет).
- `availability = (base_quantity + (QQ26 & mask)) ± delta`, 8 бит; если бит 7
  установлен, наличие = 0; затем `& 0x3F` (`GVL`). Alien items = 0.
- `unit_price_tenths = price * 4`; `total = qty * price * 4` по модулю 65536
  (`GCASH`).
- `CASH` — 4 байта в десятых кредита; `LCASH`/`MCASH` добавляют/вычитают
  16-битную сумму.
- `TNPR`: тонны — `qty + сумма(QQ20[0..12]) + 1 < CRGO` (`CRGO = capacity+2`);
  kg/g/alien — `qty + QQ20[item] < 200`.
- Cassette-продажа: всё или ничего, `AVL` не растёт.