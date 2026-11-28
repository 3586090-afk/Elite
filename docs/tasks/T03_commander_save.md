# T03 — состояние командира и собственный формат сохранения

**Этап:** после T02. **Исполнитель:** Qwen/ведущий. **Проверяющий:** DeepSeek,
`docs/tasks/T03_VERIFY.ps1`.

Корень: `C:\Users\Darlock\Desktop\Elit NEW\elite-rust`.
Эталон только для чтения: `...\elite-source-code-library-main`.

---

## 0. Правила

1. Только `std`; никаких внешних крейтов.
2. В `commander.rs`/`save.rs` нет `f32`/`f64`, нет `unsafe`.
3. Не менять T01/T02-фикстуры и `market.rs` без необходимости; если нужен
   `CargoHold::from_amounts`, добавь его аккуратно и с тестом.
4. Это **свой** формат, не совместимый с оригинальным `NA%`. Не заявлять
   совместимость с оригиналом.
5. Не писать «тесты проходят», не запустив их.

## 1. Подтверждённые поля `NA%`

`library/common/main/variable/na_per_cent-na2_per_cent.asm`:

| Смещение | Поле | Значение по умолчанию |
|---|---|---|
| #1-2 | `QQ0`, `QQ1` — координаты Lave | 20, 173 |
| #9-12 | `CASH` | 1000 (100.0 Cr в десятых) |
| #13 | `QQ14` — fuel | 70 |
| #15 | `GCNT` — galaxy | 0 |
| #16 | `LASER` front | 15 (`POW`, pulse) |
| #17-19 | rear/left/right laser | 0 |
| #22 | `CRGO` | 22 (`capacity 20 + 2`) |
| #23-39 | `QQ20` — cargo | всё 0 |
| #40 | ECM | 0 |
| #41 | fuel scoops | 0 |
| #42 | energy bomb | 0 |
| #44 | docking computer | 0 |
| #45 | galactic hyperdrive | 0 |
| #46 | escape pod | 0 |
| #51 | `NOMSL` — missiles | 3 |
| #52 | `FIST` — legal status | 0 |
| #71-72 | `TALLY` — kills | 0 |
| #73 | `SVC` — save count | 128 |

Имя по умолчанию — `JAMESON` (7 символов, `EQUS "JAMESON"`).

## 2. `crates/elite_core/src/commander.rs`

```rust
pub struct Commander {
    pub name: String,          // 1..=7 ASCII, default "JAMESON"
    pub galaxy: u8,            // 0..=7
    pub system_x: u8,
    pub system_y: u8,
    pub cash_tenths: u32,      // 100.0 Cr = 1000
    pub fuel: u8,              // 0..=70
    pub cargo: CargoHold,      // capacity 20 или 35
    pub lasers: [u8; 4],       // front/rear/left/right; 0 или 15/143
    pub missiles: u8,          // 0..=3
    pub legal_status: u8,      // FIST
    pub kills: u16,            // TALLY
    pub equipment: u8,         // биты 0..5, см. ниже
    pub save_count: u8,        // SVC
}
```

`Equipment`-биты: 0 ECM, 1 fuel scoops, 2 energy bomb, 3 docking computer,
4 galactic hyperdrive, 5 escape pod; биты 6-7 всегда 0.

Методы:
- `Commander::jameson() -> Self` — значения из таблицы;
- `Commander::validate(&self) -> Result<(), CommanderError>`;
- `Commander::has_equipment(bit) -> bool`, `set_equipment(bit, bool)`.

`CommanderError`: `BadName`, `BadFuel`, `BadGalaxy`, `BadCargo`, `BadLaser`,
`BadMissiles`, `BadEquipment`.

## 3. `crates/elite_core/src/save.rs`

Формат v1, little-endian, свой:

```
0  4  magic "ELRS"
4  1  version = 1
5  2  payload_len u16
7  N  payload
7+N 4 checksum u32 (FNV-1a по байтам 0..7+N)
```

Payload:
```
1 name_len, name bytes (ASCII, 1..=7)
1 galaxy
1 system_x
1 system_y
4 cash_tenths u32
1 fuel
1 cargo_capacity (20/35)
17 cargo amounts
4 lasers
1 missiles
1 legal_status
2 kills u16
1 equipment
1 save_count
```

`payload_len = 37 + name_len` (38..44).

API:
- `SaveGame { commander: Commander }`;
- `SaveGame::new(commander) -> Result<Self, SaveError>` (валидация);
- `SaveGame::to_bytes(&self) -> Vec<u8>`;
- `SaveGame::from_bytes(&[u8]) -> Result<Self, SaveError>`;
- `SaveError`: `BadMagic`, `UnsupportedVersion`, `Truncated`, `BadLength`,
  `BadChecksum`, `BadCommander(CommanderError)`.

Требования:
- `to_bytes` детерминирован;
- `from_bytes` не паникует на любом входе;
- проверять magic, version, длину, checksum, name, поля;
- неизвестные биты equipment → ошибка;
- cargo capacity только 20/35; суммы cargo валидируются через `CargoHold`.

Если `CargoHold` не позволяет собрать состояние из массива, добавь
`pub fn from_amounts(capacity: u8, amounts: [u8; 17]) -> Result<Self, CargoError>`
в `market.rs` и тест на него.

## 4. Тесты (`crates/elite_core/tests/commander_save.rs`)

1. `jameson_defaults` — все поля из таблицы.
2. `jameson_valid` — `validate()` ok.
3. `save_round_trip` — encode/decode, поля и cargo совпадают.
4. `save_is_deterministic` — два encode равны.
5. `bad_magic_rejected`.
6. `bad_version_rejected`.
7. `truncated_rejected` — обрезка в нескольких местах, без паники.
8. `bad_checksum_rejected` — изменить байт payload.
9. `bad_name_rejected` — пустое/8 символов/не-ASCII.
10. `bad_fields_rejected` — fuel>70, galaxy>7, missiles>3, equipment bit6.
11. `cargo_state_preserved` — купленный товар и capacity 35.
12. `unknown_equipment_bits_rejected`.

## 5. Приёмка

```powershell
cargo fmt --check
cargo check --all-targets
cargo test --workspace
cargo clippy --all-targets --all-features -- -D warnings
cargo test -p elite_core --test commander_save
powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T03_VERIFY.ps1"
```

Критерий: exit 0; тесты T01/T02 не сломаны; формат и поля соответствуют
спеке; нет float/unsafe/внешних зависимостей.