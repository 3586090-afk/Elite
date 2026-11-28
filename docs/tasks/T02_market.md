# T02 — рынок: товары, цены, наличие, трюм, деньги

**Этап:** после T01. **Исполнитель:** Qwen / ведущий (REWORK при необходимости).
**Проверяющий:** DeepSeek, `docs/tasks/T02_VERIFY.ps1`.

Корень: `C:\Users\Darlock\Desktop\Elit NEW\elite-rust`.
Эталон только для чтения: `...\elite-source-code-library-main`.

---

## 0. Правила

1. Только `std`; никаких внешних крейтов.
2. В `crates/elite_core/src/market.rs` нет `f32`/`f64`, нет `unsafe`.
3. Не менять `crates/elite_core/tests/data/market_expected.rs`,
   `docs/tests/market_expected.json`, `galaxy0_*` фикстуры.
4. Все цены/наличие — точная 8-битная арифметика 6502 с переполнением.
5. Не писать «тесты проходят», не запустив их.

## 1. Источники

| Что | Файл | Метка |
|---|---|---|
| Таблица 17 товаров | `variable/qq23.asm` | `QQ23`, макрос `ITEM` |
| `QQ26` и наличие | `subroutine/gvl.asm` | `GVL` |
| `economy * |factor|` | `subroutine/var.asm` | `var` |
| Цена и наличие | `subroutine/tt151.asm` | `TT151` |
| Место в трюме | `subroutine/tnpr.asm` | `tnpr` |
| Сделка | `subroutine/gcash.asm`, `lcash.asm`, `mcash.asm` | `GCASH`, `LCASH`, `MCASH` |
| Покупка | `subroutine/tt219.asm` | `TT219` |
| Продажа | `subroutine/tt210.asm` | `TT210` |

## 2. Формулы (cassette)

`QQ23`: `base_price`, `byte1` (sign bit 7, unit bits 5-6, |factor| bits 0-4),
`base_quantity`, `mask`.

`var`: `delta = economy * |factor|` (8-бит).

`GVL`:
```
QQ26 = DORND().A
avail = (base_quantity + (QQ26 & mask)) mod 256
avail = avail + delta  if factor < 0
avail = avail - delta  if factor >= 0
if avail & 0x80: avail = 0
avail &= 0x3F
```
Alien items (16) всегда 0: `var` обнуляет `AVL+16`, цикл `GVL` доходит до 15.

`TT151`:
```
price = (base_price + (QQ26 & mask)) mod 256
price = price - delta  if factor < 0
price = price + delta  if factor >= 0
unit_tenths = price * 4
```

`GCASH`: `total = (qty * price) * 4` mod 65536.
`LCASH`/`MCASH`: CASH — 4 байта в десятых кредита (100 Cr = 1000).

`TNPR`:
- товары 0..12: `qty + sum(QQ20[0..=12]) + 1 < CRGO`, где `CRGO = capacity + 2`;
- товары 13..16: `qty + QQ20[item] < 200`.

`TT219`: проверки в порядке наличие → место → деньги; затем
`QQ20[item] += qty`, `AVL[item] -= qty`.
`TT210` (cassette): продажа всего запаса, `CASH += qty * price * 4`,
`QQ20[item] = 0`; `AVL` не меняется.

## 3. API

`crates/elite_core/src/market.rs`:
- `ITEMS`, `Item`, `Unit`, `ITEM_COUNT`;
- `Market::generate(&mut Rng, economy)`, `Market::from_qq26`;
- `Market::{qq26, economy, availability, price_byte, unit_price_tenths}`;
- `CargoHold::{new, standard, extended, amount, can_add, add, remove, total_tonnes}`;
- `Wallet::{new, cash, debit, credit}`;
- `transaction_total(qty, price_byte) -> u16`;
- `Market::{buy, sell_all}`, `TradeError`.

`Market::buy` возвращает `Ok(total)`; при отказе — `NoStock`, `NoSpace`,
`NoCash`, `InvalidItem`, без частичных изменений.
`sell_all` — `NoCargo`/`InvalidItem`, иначе начисляет CASH и очищает товар.

## 4. Тесты

`crates/elite_core/tests/market_fixtures.rs`:
1. таблица `ITEMS` против `ITEM_TABLE`;
2. цены/наличие против `MARKET_CASES` (11 случаев economy/QQ26);
3. `Market::generate` берёт первый A из `DORND`;
4. alien items всегда 0;
5. инварианты availability <=63;
6. успешная покупка меняет stock/cargo/cash;
7. отказы: нет товара, денег, места, неверный item;
8. границы TNPR: 20/35 т, 199/200 кг;
9. продажа всего запаса;
10. продажа пустого/неверного item;
11. `GCASH` 16-битное переполнение;
12. атомарность `Wallet::debit`;
13. тоннаж не включает gold/platinum/gems.

## 5. Приёмка

```powershell
cargo fmt --check
cargo check --all-targets
cargo test --workspace
cargo clippy --all-targets --all-features -- -D warnings
cargo test -p elite_core --test market_fixtures
powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T02_VERIFY.ps1"
```

Критерий: все команды exit 0; тесты рынка проходят; T01-приёмка не сломана;
в `market.rs` нет float/unsafe/внешних зависимостей.