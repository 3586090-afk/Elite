# T05 — имена систем (`cpl`/`QQ16`) и galactic hyperdrive (`ghy`)

**Этап:** после T01 (4 твиста на систему). **Исполнитель:** `qwen/swift-iq3_xxs`.
**Проверяющий:** `docs/tasks/T05_VERIFY.ps1` (пишет ведущий).

Корень: `C:\Users\Darlock\Desktop\Elit NEW\elite-rust`.
Эталон только для чтения: `...\elite-source-code-library-main`
(BBC Micro cassette, 1984; `library/common/main`).

---

## 0. Правила

1. Только `std`; внешних крейтов нет.
2. В `crates/elite_core/src` нет `f32`/`f64` и `unsafe`.
3. T01–T04 не меняются по смыслу: `docs/tests/*`, `docs/tasks/T0[1-4]*`,
   `crates/elite_app`, `docs/source_map.json` не трогать (кроме случаев,
   явно перечисленных ниже).
4. Эталонный репозиторий только для чтения; не пушить.
5. Ожидаемые значения берутся из независимой Python-модели
   `docs/tasks/T05_gen_names.py` и из комментариев эталона, **не** из кода под
   тестом.
6. Фикстура `crates/elite_core/tests/data/names_expected.rs` генерируется
   `python docs/tasks/T05_gen_names.py`; руками значения не править.

---

## 1. Источники эталона

| Что | Файл, строки | Что взято |
|---|---|---|
| Имя системы | `subroutine/cpl.asm:17-98` | 3/4 итерации, токен из `s2_hi`, twist, backup/restore |
| Таблица токенов | `variable/qq16.asm:24-55` | 32 пары букв, токены 128..159 |
| Один твист | `subroutine/tt54.asm:35-67` | `s0=s1; s1=s2; s2=(s0+s1)+s1` по модулю 65536 |
| Шаг системы | `subroutine/tt20.asm:17-28` | 4 твиста на номер системы |
| Стартовые сиды | `variable/na_per_cent-na2_per_cent.asm:118-123` | `QQ21` галактики 0 = `&5A4A,&0248,&B753` |
| Galactic jump | `subroutine/ghy.asm:191-239` | ROL каждого из 6 байтов `QQ21`, `GCNT` |
| Условия прыжка | `subroutine/ghy.asm:73-160` | `GHYP != 0`, одноразовое использование, `FIST = 0` |
| Точка прибытия | `subroutine/ghy.asm:270-276` | `(QQ9, QQ10) = (96, 96)` |
| Цикл галактик | `variable/qq21.asm:9-12` | 8 прыжков = исходные сиды |

Порядок байтов `QQ15`/`QQ21` — little-endian (`EQUW`):
`[s0_lo, s0_hi, s1_lo, s1_hi, s2_lo, s2_hi]`.

---

## 2. Формулы (CONFIRMED)

### 2.1 Имя системы — `cpl.asm:17-98`

```text
T = 2, если бит 6 байта s0_lo (QQ15+0) сброшен, иначе T = 3   (cpl.asm:32-44)
повторить T+1 раз (3 итерации, если бит 6 сброшен, иначе 4):
    token = s2_hi & 0x1F            # QQ15+5; читается ДО твиста  (cpl.asm:55-56)
    если token != 0:                # иначе пара букв не печатается (cpl.asm:58-59)
        напечатать QQ16[token]      # token 1..31 -> токены 129..159 (cpl.asm:61-68)
    twist(QQ15)                     # TT54 (cpl.asm:76)
восстановить QQ15 из QQ19           # TT56 (cpl.asm:82-95)
```

Следствия:
- `QQ16` — 32 токена 128..159, индекс = `token - 128`; `QQ16[0] = "AL"`
  (токен 128) **недостижим** в именах: значение 0 пропускается до `ORA #128`;
- максимум 4 токена = 8 символов, минимум 2 символа;
- имя зависит только от текущего `QQ15`, входные сиды не мутируются.

### 2.2 Galactic hyperdrive — `ghy.asm`

```text
если GHYP == 0: выйти без изменений        (ghy.asm:75-77)
GHYP = 0                                   (ghy.asm:149-150, одноразовый)
FIST = 0                                   (ghy.asm:152-153)
GCNT = (GCNT + 1) & 7                      (ghy.asm:204-210)
для X = 5..0: QQ21[X] = ROL(QQ21[X], 1)    (ghy.asm:227-239, метка G1)
QQ9 = QQ10 = 96                            (ghy.asm:270-276)
```

- ROL — именно циклический сдвиг внутри байта: `01234567 -> 12345670`;
- 8 прыжков возвращают исходные 6 байтов (`qq21.asm:9-12`).

### 2.3 Что реализуется в этом задании

Уровень `elite_core::universe` (чистые функции, без экранов):

| Элемент | Смысл |
|---|---|
| `system_name(&Seeds) -> String` | имя по §2.1 |
| `QQ16_TOKENS: [&str; 32]` | таблица токенов 128..159 |
| `rotate_galaxy_seeds(Seeds) -> Seeds` | один galactic jump по §2.2 |
| `galaxy_seeds_after_jumps(u8) -> Seeds` | 0..7 прыжков, цикл по 8 |
| `next_galaxy_count(u8) -> u8` | `(GCNT + 1) & 7` |
| `GALACTIC_HYPERSPACE_ARRIVE` | `(96, 96)` |

### 2.4 Вне объёма T05 (DEVIATION/UNKNOWN)

1. Экранное использование имён (`TT167`/`TT213`/`TT219`, списки систем T04) —
   отдельная задача; T05 не меняет `elite_app`.
2. `GHYP`-оборудование, одноразовость, `FIST = 0`, выбор ближайшей системы
   после `(96, 96)` (`TT111`), счётчик/звук `wW` — уровень приложения и
   полёта; в T05 фиксируются только формулы и константа прибытия.
3. Кассетный баг `ghy.asm:296-314`: оригинальная кассета не вызывает `TT111`
   после `(96, 96)` и может высадить «в пустоту». Исправление `_STH_CASSETTE`
   не переносится молча; выбор фиксируется, когда появится app-level прыжок.
4. `?` в токене 143 (`A?`) — буквальное содержимое `qq16.asm`, не опечатка.

---

## 3. Тесты (`crates/elite_core/tests/names_fixtures.rs`)

Фикстура: `data/names_expected.rs` — 256 имён + 8 наборов `QQ21` + `GCNT`.

| Тест | Что проверяет |
|---|---|
| `lave_system_seven_name_is_lave` | Lave = 7, `(20,173)`, имя `LAVE` |
| `tibedied_system_zero_name_is_tibedied` | система 0 = стартовые сиды, `TIBEDIED` |
| `all_256_system_names_match_python_model` | все 256 имён против Python-модели |
| `spot_names_match_hardcoded_literals` | 16 имён литералами (0..15) |
| `atlas_names_from_reference_comments` | `TIONISLA` 124, `ORRERE` 193, `QUTIRI` 227 |
| `system_name_does_not_mutate_seeds` | backup/restore `QQ19` |
| `name_shape_and_token_rules` | чётная длина ≤ 8, все пары из `QQ16`, 96 систем с 4 токенами |
| `qq16_token_table_matches_reference` | таблица 32 токенов 128..159 |
| `galactic_jump_is_rol_of_each_seed_byte` | ROL по каждому из 6 байтов |
| `eight_galactic_jumps_return_to_original_seeds` | цикл 8 |
| `galaxy_seeds_after_jumps_match_fixture` | 0..7 прыжков против фикстуры |
| `galaxy_count_cycles_zero_to_seven` | `GCNT` 0..7 и `(96,96)` |
| `seeds_semantics_and_byte_order_unchanged` | T01-семантика `system_seeds` не сломана |

Исправлено 29.11.2026: в `qq16_token_table_matches_reference` таблица объявлена
как `[&str; 32]`, `QQ16_TOKENS[0] == "AL"`, `QQ16_TOKENS[token]` для `token`
1..31; в `eight_galactic_jumps_return_to_original_seeds` промежуточные прыжки
1..=7 отличаются от исходных сида, 8-й возвращает исходные (`qq21.asm:9-12`);
в `galactic_jump_is_rol_of_each_seed_byte` используется `byte.rotate_left(1)`
(эквивалент 6502 `ROL`, требование `clippy::manual_rotate`).

---

## 4. Приёмка

```powershell
cargo fmt --all
cargo fmt --check
cargo check --all-targets
cargo test --workspace
cargo clippy --all-targets --all-features -- -D warnings
cargo test -p elite_core --test names_fixtures
powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T05_VERIFY.ps1"
```

Критерий: все команды exit 0; `names_fixtures` — 13 тестов; T01–T04 VERIFY
по-прежнему зелёные; в `elite_core/src` нет float/unsafe/внешних крейтов.

---

## 5. Отчёт исполнителя

1. Изменённые файлы и причина.
2. Реальный вывод каждой команды (exit code, число тестов).
3. Что было сломано (WIP) и как исправлено, со ссылкой на строки эталона.
4. Что осталось за рамками T05 (см. §2.4).