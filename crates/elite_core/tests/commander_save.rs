//! Тесты T03: состояние командира и собственный формат сохранения v1.
//!
//! Формат свой, не совместимый с оригинальным `NA%`: тесты сверяют значения по
//! умолчанию с таблицей `NA%` и проверяют отказ на битом входе.

use elite_core::commander::{
    self, Commander, CommanderError, DEFAULT_NAME, EQUIP_ESCAPE_POD, EQUIP_FUEL_SCOOPS, LASER_BEAM,
    LASER_FRONT, LASER_NONE, LASER_PULSE, MAX_FUEL, NAME_MAX_LEN,
};
use elite_core::market::{
    CargoError, CargoHold, Market, Wallet, EXTENDED_CAPACITY, STANDARD_CAPACITY,
};
use elite_core::save::{checksum, SaveError, SaveGame, FORMAT_VERSION, HEADER_LEN, MAGIC};

/// Смещение фиксированного блока payload: байт длины имени + 7 символов имени.
const FIXED_BASE: usize = 1 + NAME_MAX_LEN;

/// Смещение поля фиксированного блока в payload для имени длины `NAME_MAX_LEN`.
const fn field(fixed: usize) -> usize {
    FIXED_BASE + fixed
}

const IDX_NAME_LEN: usize = 0;
const IDX_GALAXY: usize = field(0);
const IDX_FUEL: usize = field(7);
const IDX_CAPACITY: usize = field(8);
const IDX_CARGO: usize = field(9);
const IDX_LASERS: usize = field(26);
const IDX_MISSILES: usize = field(30);
const IDX_EQUIPMENT: usize = field(34);
const IDX_SAVE_COUNT: usize = field(35);

fn jameson_save() -> SaveGame {
    SaveGame::new(Commander::jameson()).expect("jameson is valid")
}

fn jameson_bytes() -> Vec<u8> {
    jameson_save().to_bytes()
}

fn payload_of(bytes: &[u8]) -> Vec<u8> {
    let len = usize::from(u16::from_le_bytes([bytes[5], bytes[6]]));
    bytes[HEADER_LEN..HEADER_LEN + len].to_vec()
}

/// Собрать корректный файл вокруг payload: заголовок + FNV-1a checksum.
fn seal(payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&[FORMAT_VERSION]);
    out.extend_from_slice(&(payload.len() as u16).to_le_bytes());
    out.extend_from_slice(payload);
    out.extend_from_slice(&checksum(&out).to_le_bytes());
    out
}

/// Payload стартового командира с заменой байтов.
fn payload_with(edits: &[(usize, u8)]) -> Vec<u8> {
    let mut payload = payload_of(&jameson_bytes());
    for &(index, value) in edits {
        payload[index] = value;
    }
    payload
}

fn file_with(edits: &[(usize, u8)]) -> Vec<u8> {
    seal(&payload_with(edits))
}

// 1.
#[test]
fn jameson_defaults() {
    let c = Commander::jameson();

    assert_eq!(c.name, DEFAULT_NAME);
    assert_eq!(c.galaxy, 0, "GCNT");
    assert_eq!(c.system_x, 20, "QQ0: Lave X");
    assert_eq!(c.system_y, 173, "QQ1: Lave Y");
    assert_eq!(c.cash_tenths, 1000, "CASH = 100.0 Cr");
    assert_eq!(c.fuel, MAX_FUEL, "QQ14");
    assert_eq!(c.cargo.capacity(), STANDARD_CAPACITY, "CRGO: 20 т");
    assert_eq!(c.cargo.amounts(), [0u8; 17], "QQ20: пустой трюм");
    assert_eq!(c.lasers, [15, 0, 0, 0], "LASER: только передний пульс");
    assert_eq!(c.lasers[LASER_FRONT], LASER_PULSE);
    assert_eq!(c.lasers[1], LASER_NONE);
    assert_eq!(c.missiles, 3, "NOMSL");
    assert_eq!(c.legal_status, 0, "FIST");
    assert_eq!(c.kills, 0, "TALLY");
    assert_eq!(c.equipment, 0, "оборудование по умолчанию");
    assert_eq!(c.save_count, 128, "SVC");
}

// 2.
#[test]
fn jameson_valid() {
    let c = Commander::jameson();
    assert_eq!(c.validate(), Ok(()));

    // Балочные лазеры и всё известное оборудование (биты 0..5) валидны.
    let mut full = Commander::jameson();
    full.lasers = [LASER_BEAM, LASER_BEAM, LASER_BEAM, LASER_BEAM];
    full.equipment = 0b0011_1111;
    assert_eq!(full.validate(), Ok(()));
    assert!(full.has_equipment(EQUIP_FUEL_SCOOPS));
    assert!(full.has_equipment(EQUIP_ESCAPE_POD));

    full.set_equipment(EQUIP_FUEL_SCOOPS, false);
    assert!(!full.has_equipment(EQUIP_FUEL_SCOOPS));
    assert_eq!(full.equipment, 0b0011_1101);
    assert_eq!(full.validate(), Ok(()));
}

// 3.
#[test]
fn save_round_trip() {
    let original = jameson_save();
    let bytes = original.to_bytes();

    assert_eq!(&bytes[..4], b"ELRS");
    assert_eq!(bytes[4], 1, "version");
    let payload_len = usize::from(u16::from_le_bytes([bytes[5], bytes[6]]));
    assert_eq!(payload_len, 37 + DEFAULT_NAME.len(), "37 + name_len");
    assert_eq!(bytes.len(), HEADER_LEN + payload_len + 4, "файл целиком");

    let decoded = SaveGame::from_bytes(&bytes).expect("round trip decode");
    assert_eq!(decoded, original);
    assert_eq!(decoded.commander.name, DEFAULT_NAME);
    assert_eq!(decoded.commander.galaxy, 0);
    assert_eq!(decoded.commander.system_x, 20);
    assert_eq!(decoded.commander.system_y, 173);
    assert_eq!(decoded.commander.cash_tenths, 1000);
    assert_eq!(decoded.commander.fuel, 70);
    assert_eq!(decoded.commander.cargo.capacity(), STANDARD_CAPACITY);
    assert_eq!(
        decoded.commander.cargo.amounts(),
        [0u8; 17],
        "трюм сохранён"
    );
    assert_eq!(decoded.commander.cargo, Commander::jameson().cargo);
    assert_eq!(decoded.commander.lasers, [15, 0, 0, 0]);
    assert_eq!(decoded.commander.missiles, 3);
    assert_eq!(decoded.commander.legal_status, 0);
    assert_eq!(decoded.commander.kills, 0);
    assert_eq!(decoded.commander.equipment, 0);
    assert_eq!(decoded.commander.save_count, 128);

    // u32/u16-поля little-endian, 16-битные координаты галактики и максимумы.
    let mut rich = Commander::jameson();
    rich.cash_tenths = 1_234_567_890;
    rich.kills = 65_535;
    rich.legal_status = 200;
    rich.save_count = 255;
    rich.galaxy = 7;
    rich.system_x = 1;
    rich.system_y = 1;
    rich.lasers = [LASER_PULSE, LASER_BEAM, LASER_NONE, LASER_BEAM];
    rich.equipment = 0b0011_1111;
    let rich = SaveGame::new(rich).expect("rich commander is valid");
    let decoded = SaveGame::from_bytes(&rich.to_bytes()).expect("rich decode");
    assert_eq!(decoded, rich);
    assert_eq!(decoded.commander.cash_tenths, 1_234_567_890);
    assert_eq!(decoded.commander.kills, 65_535);
}

// 4.
#[test]
fn save_is_deterministic() {
    let first = jameson_save().to_bytes();
    let second = jameson_save().to_bytes();
    assert_eq!(first, second);

    let third = SaveGame::from_bytes(&first).expect("decode").to_bytes();
    assert_eq!(first, third, "decode/encode не меняет файл");
}

// 5.
#[test]
fn bad_magic_rejected() {
    let bytes = jameson_bytes();

    for position in 0..4 {
        let mut broken = bytes.clone();
        broken[position] = b'X';
        assert_eq!(
            SaveGame::from_bytes(&broken),
            Err(SaveError::BadMagic),
            "magic byte {position}"
        );
    }

    assert_eq!(
        SaveGame::from_bytes(b"XLRS\x01\x2c\x00"),
        Err(SaveError::BadMagic)
    );
    assert_eq!(
        SaveGame::from_bytes(b"NA2%\x01\x2c\x00"),
        Err(SaveError::BadMagic),
        "оригинальная сигнатура не читается"
    );
}

// 6.
#[test]
fn bad_version_rejected() {
    let bytes = jameson_bytes();
    assert_eq!(bytes[4], FORMAT_VERSION);
    assert!(SaveGame::from_bytes(&bytes).is_ok());

    for version in [0u8, 2, 3, 128, 255] {
        let mut broken = bytes.clone();
        broken[4] = version;
        assert_eq!(
            SaveGame::from_bytes(&broken),
            Err(SaveError::UnsupportedVersion),
            "version {version}"
        );
    }
}

// 7.
#[test]
fn truncated_rejected() {
    let bytes = jameson_bytes();

    for cut in [1usize, 3, 4, 6, 7, 8, 16, 30, 44, 51, 54] {
        let truncated = &bytes[..bytes.len() - cut];
        assert_eq!(
            SaveGame::from_bytes(truncated),
            Err(SaveError::Truncated),
            "cut {cut}, len {}",
            truncated.len()
        );
    }

    assert_eq!(SaveGame::from_bytes(&[]), Err(SaveError::Truncated));
    assert_eq!(
        SaveGame::from_bytes(b"ELRS\x01\x08\x00"),
        Err(SaveError::BadLength),
        "payload_len вне 38..=44"
    );

    // Обещанный payload длиннее файла.
    let mut declared = jameson_bytes();
    declared[5] = 44;
    declared = declared[..declared.len() - 4].to_vec();
    assert_eq!(
        SaveGame::from_bytes(&declared),
        Err(SaveError::Truncated),
        "без checksum"
    );
}

// 8.
#[test]
fn bad_checksum_rejected() {
    let bytes = jameson_bytes();

    // Байт payload меняется, старая контрольная сумма остаётся.
    for position in [
        HEADER_LEN,
        HEADER_LEN + 1,
        HEADER_LEN + IDX_CARGO,
        HEADER_LEN + IDX_LASERS,
        HEADER_LEN + IDX_SAVE_COUNT,
    ] {
        let mut broken = bytes.clone();
        broken[position] = broken[position].wrapping_add(1);
        assert_eq!(
            SaveGame::from_bytes(&broken),
            Err(SaveError::BadChecksum),
            "payload byte {position}"
        );
    }

    // Изменение checksum-байта тоже ловится.
    let tail = bytes.len() - 1;
    let mut broken = bytes.clone();
    broken[tail] = broken[tail].wrapping_add(1);
    assert_eq!(SaveGame::from_bytes(&broken), Err(SaveError::BadChecksum));

    // Тот же payload с пересчитанной суммой читается.
    let sealed = seal(&payload_of(&bytes));
    assert_eq!(sealed, bytes, "seal воспроизводит файл");
    assert!(SaveGame::from_bytes(&sealed).is_ok());
}

// 9.
#[test]
fn bad_name_rejected() {
    // Пустое имя.
    assert_eq!(
        SaveGame::from_bytes(&file_with(&[(IDX_NAME_LEN, 0)])),
        Err(SaveError::BadCommander(CommanderError::BadName)),
        "name_len 0"
    );

    // Имя из 8 символов.
    assert_eq!(
        SaveGame::from_bytes(&file_with(&[(IDX_NAME_LEN, 8)])),
        Err(SaveError::BadCommander(CommanderError::BadName)),
        "name_len 8"
    );

    // Не-ASCII в байтах имени.
    assert_eq!(
        SaveGame::from_bytes(&file_with(&[(FIXED_BASE - 1, 0xD0)])),
        Err(SaveError::BadCommander(CommanderError::BadName)),
        "байт 0xD0 в имени"
    );

    // Тот же контроль по validate() и SaveGame::new.
    let mut c = Commander::jameson();
    c.name = String::new();
    assert_eq!(c.validate(), Err(CommanderError::BadName));

    c.name = "ABCDEFGH".to_string();
    assert_eq!(c.validate(), Err(CommanderError::BadName));
    assert!(matches!(
        SaveGame::new(c.clone()),
        Err(SaveError::BadCommander(CommanderError::BadName))
    ));

    c.name = "ЖAMESON".to_string();
    assert_eq!(c.validate(), Err(CommanderError::BadName));
    assert!(matches!(
        SaveGame::new(c.clone()),
        Err(SaveError::BadCommander(CommanderError::BadName))
    ));

    // 1..=7 ASCII — норма.
    for name in ["A", "AB", "ABCDEF", "ABCDEFG"] {
        c.name = name.to_string();
        assert_eq!(c.validate(), Ok(()), "имя {name}");
        let save = SaveGame::new(c.clone()).expect("valid name");
        assert_eq!(
            SaveGame::from_bytes(&save.to_bytes()).expect("decode"),
            save
        );
    }
}

// 10.
#[test]
fn bad_fields_rejected() {
    let cases = [
        ("fuel 71", [(IDX_FUEL, 71u8)], CommanderError::BadFuel),
        ("galaxy 8", [(IDX_GALAXY, 8u8)], CommanderError::BadGalaxy),
        (
            "missiles 4",
            [(IDX_MISSILES, 4u8)],
            CommanderError::BadMissiles,
        ),
        (
            "equipment bit6",
            [(IDX_EQUIPMENT, 0x40u8)],
            CommanderError::BadEquipment,
        ),
        ("laser 14", [(IDX_LASERS, 14u8)], CommanderError::BadLaser),
        (
            "capacity 22",
            [(IDX_CAPACITY, 22u8)],
            CommanderError::BadCargo,
        ),
    ];

    for (label, edits, expected) in cases {
        let bytes = file_with(&edits);
        assert_eq!(
            SaveGame::from_bytes(&bytes),
            Err(SaveError::BadCommander(expected)),
            "{label}"
        );
    }

    // Прямая валидация тех же значений.
    let mut c = Commander::jameson();
    c.fuel = 71;
    assert_eq!(c.validate(), Err(CommanderError::BadFuel));

    c = Commander::jameson();
    c.galaxy = 8;
    assert_eq!(c.validate(), Err(CommanderError::BadGalaxy));

    c = Commander::jameson();
    c.missiles = 4;
    assert_eq!(c.validate(), Err(CommanderError::BadMissiles));

    c = Commander::jameson();
    c.lasers = [LASER_PULSE, 20, LASER_NONE, LASER_NONE];
    assert_eq!(c.validate(), Err(CommanderError::BadLaser));

    c = Commander::jameson();
    c.cargo = CargoHold::new(22);
    assert_eq!(c.validate(), Err(CommanderError::BadCargo), "CRGO 22");

    c = Commander::jameson();
    c.cargo = CargoHold::new(35);
    assert_eq!(c.validate(), Ok(()), "большой трюм 35 т");

    // kills и SVC без дополнительных ограничений.
    c = Commander::jameson();
    c.kills = 65_535;
    c.save_count = 255;
    assert_eq!(c.validate(), Ok(()));
}

// 11.
#[test]
fn cargo_state_preserved() {
    let mut hold = CargoHold::extended();
    assert_eq!(hold.capacity(), EXTENDED_CAPACITY);

    let mut wallet = Wallet::new(100_000);
    let mut market = Market::from_qq26(0, 7);

    let food_spent = market
        .buy(&mut hold, &mut wallet, 0, 7)
        .expect("food is affordable");
    let gold_spent = market
        .buy(&mut hold, &mut wallet, 13, 9)
        .expect("gold is affordable in kg");

    let mut c = Commander::jameson();
    c.cargo = hold.clone();
    c.cash_tenths = wallet.cash();
    c.kills = 12;
    c.legal_status = 40;
    c.set_equipment(EQUIP_FUEL_SCOOPS, true);
    c.save_count = 3;

    let save = SaveGame::new(c.clone()).expect("cargo commander is valid");
    let decoded = SaveGame::from_bytes(&save.to_bytes()).expect("cargo decode");

    assert_eq!(decoded, save);
    assert_eq!(decoded.commander.cargo.capacity(), EXTENDED_CAPACITY);
    assert_eq!(decoded.commander.cargo.amounts(), hold.amounts());
    assert_eq!(decoded.commander.cargo.amount(0), 7, "Food");
    assert_eq!(decoded.commander.cargo.amount(13), 9, "Gold");
    assert_eq!(
        decoded.commander.cargo.total_tonnes(),
        7,
        "золото не тоннаж"
    );
    assert_eq!(
        decoded.commander.cash_tenths,
        100_000 - u32::from(food_spent) - u32::from(gold_spent)
    );
    assert_eq!(decoded.commander.kills, 12);
    assert_eq!(decoded.commander.legal_status, 40);
    assert!(decoded.commander.has_equipment(EQUIP_FUEL_SCOOPS));
    assert_eq!(decoded.commander.save_count, 3);

    // Вместимость проверяется при чтении: 0 т не проходит.
    assert_eq!(
        SaveGame::from_bytes(&file_with(&[(IDX_CAPACITY, 0)])),
        Err(SaveError::BadCommander(CommanderError::BadCargo)),
        "вместимость 0"
    );
}

// 12.
#[test]
fn unknown_equipment_bits_rejected() {
    for bit in [6u8, 7] {
        let mut c = Commander::jameson();
        c.equipment |= 1u8 << bit;
        assert_eq!(c.validate(), Err(CommanderError::BadEquipment), "bit {bit}");
    }

    for value in [0x40u8, 0x80, 0xC0, 0xFF] {
        let bytes = file_with(&[(IDX_EQUIPMENT, value)]);
        assert_eq!(
            SaveGame::from_bytes(&bytes),
            Err(SaveError::BadCommander(CommanderError::BadEquipment)),
            "equipment {value:#04X}"
        );
    }

    // set_equipment игнорирует неизвестные биты и не паникует.
    let mut c = Commander::jameson();
    c.set_equipment(6, true);
    c.set_equipment(7, true);
    c.set_equipment(200, true);
    assert_eq!(c.equipment, 0);
    assert!(!c.has_equipment(6));
    assert!(!c.has_equipment(7));
    assert_eq!(c.validate(), Ok(()));

    assert_eq!(commander::EQUIPMENT_KNOWN_BITS, 0b0011_1111);
    assert_eq!(commander::EQUIPMENT_MAX, 0b0011_1111, "биты 6-7 всегда 0");
}

// Дополнительно: `CargoHold::from_amounts` для восстановленного трюма.
#[test]
fn cargo_hold_from_amounts() {
    let amounts = [1u8, 2, 3, 4, 5, 6, 7, 7, 0, 0, 0, 0, 0, 14, 15, 16, 17];
    let loaded = CargoHold::from_amounts(EXTENDED_CAPACITY, amounts).expect("35 t hold");
    assert_eq!(loaded.capacity(), EXTENDED_CAPACITY);
    assert_eq!(loaded.amounts(), amounts);
    assert_eq!(loaded.total_tonnes(), 35, "сумма товаров 0..12");
    assert_eq!(loaded.amount(13), 14);

    assert_eq!(
        CargoHold::from_amounts(STANDARD_CAPACITY, [20u8; 17]),
        Err(CargoError::Overloaded),
        "17 * 20 т > 20 т"
    );
    assert_eq!(
        CargoHold::from_amounts(
            STANDARD_CAPACITY,
            [21, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        ),
        Err(CargoError::Overloaded),
        "21 т > 20 т"
    );
    assert_eq!(
        CargoHold::from_amounts(22, [0u8; 17]),
        Err(CargoError::BadCapacity),
        "CRGO = capacity + 2, а не вместимость"
    );
    assert_eq!(
        CargoHold::from_amounts(0, [0u8; 17]),
        Err(CargoError::BadCapacity)
    );
    assert_eq!(
        CargoHold::from_amounts(30, [0u8; 17]),
        Err(CargoError::BadCapacity),
        "только 20 и 35"
    );

    let mut special = [0u8; 17];
    special[16] = 200;
    assert_eq!(
        CargoHold::from_amounts(EXTENDED_CAPACITY, special),
        Err(CargoError::SpecialLimit),
        "предел tnpr = 200"
    );

    let mut special_ok = [0u8; 17];
    special_ok[16] = 199;
    assert!(CargoHold::from_amounts(EXTENDED_CAPACITY, special_ok).is_ok());

    // Пустой трюм стандартной вместимости — ровно стартовое состояние.
    let empty = CargoHold::from_amounts(STANDARD_CAPACITY, [0u8; 17]).expect("empty 20 t");
    assert_eq!(empty, Commander::jameson().cargo);
}
