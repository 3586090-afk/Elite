# Эталонные данные T01

## `galaxy0_and_rng_expected.json`

Данные предыдущей итерации: DORND (24 шага), LL5, MULTU, twist и 256 строк
`GALAXY0_SYSTEMS`. **Важно:** строки `GALAXY0_SYSTEMS` здесь — 256
последовательных TT54-шагов (один twist на строку), а не 256 систем
галактики. Они корректны как проверка twist-последовательности, но не как
список систем.

## `crates/elite_core/tests/data/galaxy0_expected.rs`

Те же константы в Rust. `GALAXY0_SYSTEMS` сохранён без изменений и
используется тестом `legacy_fixture_is_twist_sequence`.

## `crates/elite_core/tests/data/galaxy0_systems_expected.rs`

Новый корректный список 256 систем: `system_seeds(i) = 4*i` TT54-шагов.
Lave — индекс 7. Сгенерирован независимой Python-моделью инструкций
`tt54`/`tt20`/`tt24`; не кодом Rust под тестом и не изменялся под результат.

## `market_expected.json` и `market_expected.rs`

Таблица `QQ23` (17 товаров) и 11 случаев `(economy, QQ26)` с ожидаемыми
`price_byte` и `availability`. Получены независимой Python-моделью
`TT151`/`GVL`/`var` с 8-битной арифметикой; код Rust их не генерирует.

## Почему появился второй fixture

`TT20` делает четыре twist на систему (`tt20.asm:17-28`), а `TT111`
вызывает его 256 раз. Один twist на систему — ошибка, которая даёт неверную
галактику. Подробности — `docs/KNOWN_DIFFERENCES.md`, D001.