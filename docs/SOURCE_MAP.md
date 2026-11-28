# SOURCE_MAP

| Подсистема | Исходный файл | Метка/процедура | Назначение | Будущий модуль Rust | Статус |
|---|---|---|---|---|---|
| RNG | `library/common/main/subroutine/dornd.asm` | `DORND`, `DORND2` | 4-байтный генератор | `elite_core::rng` | **готово, тесты** |
| Умножение | `.../multu.asm`, `mu11.asm` | `MULTU`, `MU11` | `(A P)=P*Q` | `elite_core::math::multu` | **готово, тесты** |
| Квадрат | `.../squa2.asm` | `SQUA2` | `(A P)=A*A` | `elite_core::math::squa2` | **готово, тесты** |
| Корень | `.../ll5.asm` | `LL5` | `Q=SQRT(R Q)` | `elite_core::math::sqrt_ll5` | **готово, тесты** |
| Twist | `.../tt54.asm` | `TT54` | один twist сидов | `elite_core::universe::Seeds::twist` | **готово, тесты** |
| Следующая система | `.../tt20.asm` | `TT20` | 4 twist | `Seeds::system_seeds` | **готово, тесты** |
| Данные системы | `.../tt24.asm` | `TT24` | econ/gov/tech/pop/prod | `Seeds::system_data` | **готово, тесты** |
| Координаты | `.../tt23.asm`, `tt111.asm` | `TT23`, `TT111` | x=s1_hi, y=s0_hi | `Seeds::galactic_x/y` | **готово, тесты** |
| Сиды системы 0 | `.../tt81.asm` | `TT81` | `QQ21`→`QQ15` | `GALAXY0_SEEDS` | **готово** |
| Имя системы | `.../cpl.asm`, `variable/qq16.asm` | `cpl`, `QQ16` | 3–4 токена | `universe::name` | не начато |
| Galactic hyperdrive | `.../ghy.asm` | `ghy` | `ROL` сидов | `universe::galaxy` | не начато |
| Рынок (ядро) | `.../variable/qq23.asm`, `gvl.asm`, `tt151.asm`, `tnpr.asm`, `var.asm`, `gcash.asm` | `QQ23`, `GVL`, `TT151`, `tnpr`, `var`, `GCASH` | цены/наличие/трюм/деньги | `elite_core::market` | **готово, тесты** |
| RNG для рынка | `.../variable/qq26.asm` | `QQ26` | случайная маска | `Market::generate` | **готово** |
| Экраны рынка | `.../tt167.asm`, `tt213.asm`, `tt219.asm`, `tt210.asm` | `TT167`, `TT213`, `TT219`, `TT210` | Market/Inventory/Buy/Sell | `elite_app` | не начато |
| Полёт | `.../main_flight_loop_part_*_of_16.asm` | `M%` | главный цикл | `elite_core::flight` | не начато |
| Станция/стыковка | `.../` docked + station | `TT102`, docked | стыковка | `elite_core::station` | не начато |
| Бой | `.../killshp.asm`, `laser.asm`, `main_flight_loop` | `killshp`, `laser` | повреждения/лазеры | `elite_core::combat` | не начато |
| Сохранения (свой формат) | `.../SVE`, `LOD`, `NA%` | `SVE`, `LOD` | состояние командира | `elite_core::save` | **готово, тесты** (не совместим с оригиналом) |
| Оригинальный формат `NA%` | `.../variable/na_per_cent-na2_per_cent.asm` | `NA%` | байтовый формат/checksums | `save`/`tools` | не начато |

## Правило

Названия меток/файлов не выдумываются. Если подсистема ещё не разобрана,
в таблице стоит «не начато», а не правдоподобное имя.