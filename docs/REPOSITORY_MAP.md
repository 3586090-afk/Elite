# REPOSITORY_MAP

Карта эталонного репозитория:
`C:\Users\Darlock\Desktop\Elit NEW\elite-source-code-library-main`
(далее пути относительно него). Репозиторий только для чтения.

## Верхний уровень

| Путь | Назначение | Статус |
|---|---|---|
| `README.md` | общее описание библиотеки, сборка, права | прочитано |
| `Makefile` | сборка вариантов через `make`/BeebAsm | не запускалось |
| `library/` | общий исходный код, разложенный по версиям | изучено частично |
| `versions/` | десять готовых деревьев версий (сборка, вывод, бинарники) | просмотрено |
| `.gitignore`, `.gitattributes` | служебные файлы репозитория | не изменялись |

## `library/`

| Каталог | Содержимое |
|---|---|
| `common/main/` | общий BBC/6502 код: `subroutine/`, `variable/`, `workspace/`, `macro/` |
| `common/loader/` | общий загрузчик |
| `cassette/`, `disc/`, `electron/`, `6502sp/` | платформенные исходники |
| `master/`, `c64/`, `apple/`, `nes/`, `demo/`, `elite-a/` | остальные версии |
| `original/`, `enhanced/`, `advanced/` | общие блоки для групп версий |

## `library/common/main/` (используется T01)

- `subroutine/dornd.asm` — RNG.
- `subroutine/multu.asm`, `mu11.asm`, `squa2.asm`, `ll5.asm` — арифметика.
- `subroutine/tt54.asm` — twist сидов.
- `subroutine/tt20.asm` — четыре twist = следующая система.
- `subroutine/tt24.asm` — экономика/правительство/tech/population/productivity.
- `subroutine/tt23.asm`, `tt111.asm` — координаты и ближайшая система.
- `subroutine/tt81.asm` — копирование сидов системы 0 из `QQ21`.
- `subroutine/ghy.asm` — galactic hyperdrive, поворот байтов `QQ21`.
- `subroutine/cpl.asm`, `variable/qq16.asm` — генерация имени системы.
- `variable/rand.asm` — `RAND..RAND+3`.
- `variable/qq15.asm` — сиды выбранной системы.
- `variable/qq21.asm` — сиды системы 0 текущей галактики.
- `variable/na_per_cent-na2_per_cent.asm` — стартовый командир, Lave, seed.
- `subroutine/tt170.asm` — главная точка входа.
- `subroutine/br1_part_1_of_2.asm`, `br1_part_2_of_2.asm` — титульные экраны/старт.
- `subroutine/main_flight_loop_part_*_of_16.asm` — основной полётный цикл.

## `versions/`

`6502sp/`, `apple/`, `c64/`, `cassette/`, `demo/`, `disc/`, `electron/`,
`elite-a/`, `master/`, `nes/`.

Каждое дерево содержит `1-source-files/`, `2-build-files/`,
`3-assembled-output/`, `4-reference-binaries/`, `5-compiled-game-discs/`,
`Makefile`, `make.bat`, `README.md`. Это важно: в `versions/` лежат не только
исходники, но и готовые артефакты; их нельзя смешивать с `library/`.

## Что ещё не изучено

- Точные различия cassette/disc в механике полёта и стыковки.
- Формат сохранений и контрольные суммы (`SVE`/`LOD`, `NA%`).
- Геометрия кораблей и таблица `ED`-формата.
- Звук, шрифты, изображения.
- Возможность воспроизводимой сборки через `make`/BeebAsm в этом окружении.