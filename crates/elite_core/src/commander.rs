//! Состояние командира: имя, положение, наличные, трюм, вооружение и оборудование.
//!
//! Имена, порядок и значения по умолчанию взяты из таблицы сохранений `NA%`
//! (`library/common/main/variable/na_per_cent-na2_per_cent.asm`):
//! `QQ0/QQ1` (Lave), `CASH`, `QQ14` (fuel), `GCNT` (galaxy), `LASER`, `CRGO`,
//! `QQ20` (cargo), `NOMSL`, `FIST`, `TALLY`, `SVC` и `EQUS "JAMESON"`.
//!
//! Это собственное состояние проекта: формат байт в памяти оригинала не
//! воспроизводится, значения только совпадают по смыслу и по умолчанию.

use crate::market::{CargoError, CargoHold, EXTENDED_CAPACITY, STANDARD_CAPACITY};
use crate::universe::{LAVE_X, LAVE_Y};

/// Минимальная длина имени командира.
pub const NAME_MIN_LEN: usize = 1;
/// Максимальная длина имени командира (`EQUS` в `NA%` — 7 символов).
pub const NAME_MAX_LEN: usize = 7;
/// Имя по умолчанию (`EQUS "JAMESON"`).
pub const DEFAULT_NAME: &str = "JAMESON";

/// Максимальный запас топлива (`QQ14` = 70).
pub const MAX_FUEL: u8 = 70;
/// Максимальный номер галактики (`GCNT` = 0..7).
pub const MAX_GALAXY: u8 = 7;
/// Максимальное число ракет (`NOMSL` = 3).
pub const MAX_MISSILES: u8 = 3;

/// Наличные по умолчанию: 100.0 Cr в десятых кредита (`CASH` = 1000).
pub const DEFAULT_CASH_TENTHS: u32 = 1000;
/// Число сохранений по умолчанию (`SVC` = 128).
pub const DEFAULT_SAVE_COUNT: u8 = 128;

/// Индекс переднего лазера в `lasers` (`LASER`, байт #16).
pub const LASER_FRONT: usize = 0;
/// Индекс заднего лазера в `lasers` (байт #17).
pub const LASER_REAR: usize = 1;
/// Индекс левого лазера в `lasers` (байт #18).
pub const LASER_LEFT: usize = 2;
/// Индекс правого лазера в `lasers` (байт #19).
pub const LASER_RIGHT: usize = 3;

/// Лазер отсутствует.
pub const LASER_NONE: u8 = 0;
/// Пульсирующий лазер (`POW` = 15).
pub const LASER_PULSE: u8 = 15;
/// Балочный лазер (143).
pub const LASER_BEAM: u8 = 143;

/// Бит 0 `equipment`: ECM (байт #40).
pub const EQUIP_ECM: u8 = 0;
/// Бит 1 `equipment`: топливные захваты (байт #41).
pub const EQUIP_FUEL_SCOOPS: u8 = 1;
/// Бит 2 `equipment`: энергетическая бомба (байт #42).
pub const EQUIP_ENERGY_BOMB: u8 = 2;
/// Бит 3 `equipment`: компьютер для стыковки (байт #44).
pub const EQUIP_DOCKING_COMPUTER: u8 = 3;
/// Бит 4 `equipment`: галактический гипердрайв (байт #45).
pub const EQUIP_GALACTIC_HYPERDRIVE: u8 = 4;
/// Бит 5 `equipment`: спасательная капсула (байт #46).
pub const EQUIP_ESCAPE_POD: u8 = 5;

/// Цены оборудования в десятых кредита, по битам 0..5 (локальная таблица
/// проекта; эталонный прайс в репозитории не зафиксирован).
pub const EQUIPMENT_PRICE_TENTHS: [u32; 6] = [10000, 5000, 50000, 10000, 500000, 50000];

/// Биты `equipment`, которым соответствуют известные устройства (0..5).
pub const EQUIPMENT_KNOWN_BITS: u8 = 0b0011_1111;
/// Максимальное значение `equipment` без неизвестных битов.
pub const EQUIPMENT_MAX: u8 = EQUIPMENT_KNOWN_BITS;

/// Ошибка валидации состояния командира.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommanderError {
    /// Имя пустое, длиннее 7 символов или содержит не-ASCII байты.
    BadName,
    /// Топливо вне диапазона 0..=70.
    BadFuel,
    /// Галактика вне диапазона 0..=7.
    BadGalaxy,
    /// Трюм: вместимость не 20/35, перегрузка или предел 200 для 13..16.
    BadCargo,
    /// Значение лазера не 0, не 15 и не 143.
    BadLaser,
    /// Ракеты вне диапазона 0..=3.
    BadMissiles,
    /// В `equipment` установлены биты 6-7.
    BadEquipment,
}

/// Командир в том виде, в котором он сохраняется игрой.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commander {
    /// Имя командира, 1..=7 ASCII-символов.
    pub name: String,
    /// Номер галактики (`GCNT`), 0..=7.
    pub galaxy: u8,
    /// Координата X текущей системы (`QQ0`).
    pub system_x: u8,
    /// Координата Y текущей системы (`QQ1`).
    pub system_y: u8,
    /// Наличные в десятых кредита (`CASH`), 100.0 Cr = 1000.
    pub cash_tenths: u32,
    /// Запас топлива (`QQ14`), 0..=70.
    pub fuel: u8,
    /// Трюм: вместимость и `QQ20` (17 товаров).
    pub cargo: CargoHold,
    /// Лазеры: передний, задний, левый, правый.
    pub lasers: [u8; 4],
    /// Число ракет (`NOMSL`), 0..=3.
    pub missiles: u8,
    /// Юридический статус (`FIST`).
    pub legal_status: u8,
    /// Число уничтоженных кораблей (`TALLY`).
    pub kills: u16,
    /// Оборудование, биты 0..5; биты 6-7 всегда 0.
    pub equipment: u8,
    /// Счётчик сохранений (`SVC`).
    pub save_count: u8,
}

impl Commander {
    /// Стартовый командир: Lave, галактика 0 и значения из таблицы `NA%`.
    pub fn jameson() -> Self {
        Self {
            name: DEFAULT_NAME.to_string(),
            galaxy: 0,
            system_x: LAVE_X,
            system_y: LAVE_Y,
            cash_tenths: DEFAULT_CASH_TENTHS,
            fuel: MAX_FUEL,
            cargo: CargoHold::standard(),
            lasers: [LASER_PULSE, LASER_NONE, LASER_NONE, LASER_NONE],
            missiles: MAX_MISSILES,
            legal_status: 0,
            kills: 0,
            equipment: 0,
            save_count: DEFAULT_SAVE_COUNT,
        }
    }

    /// Проверка всех полей состояния.
    pub fn validate(&self) -> Result<(), CommanderError> {
        validate_name(&self.name)?;

        if self.galaxy > MAX_GALAXY {
            return Err(CommanderError::BadGalaxy);
        }
        if self.fuel > MAX_FUEL {
            return Err(CommanderError::BadFuel);
        }
        if self.missiles > MAX_MISSILES {
            return Err(CommanderError::BadMissiles);
        }
        for &laser in &self.lasers {
            if !matches!(laser, LASER_NONE | LASER_PULSE | LASER_BEAM) {
                return Err(CommanderError::BadLaser);
            }
        }
        if self.equipment & !EQUIPMENT_KNOWN_BITS != 0 {
            return Err(CommanderError::BadEquipment);
        }

        // Трюм собираем через рынок: вместимость 20/35, сумма тонн и предел
        // 200 для товаров 13..16 проверяются в одном месте.
        match CargoHold::from_amounts(self.cargo.capacity(), self.cargo.amounts()) {
            Ok(_) => Ok(()),
            Err(CargoError::BadCapacity)
            | Err(CargoError::Overloaded)
            | Err(CargoError::SpecialLimit) => Err(CommanderError::BadCargo),
        }
    }

    /// Установлен ли бит оборудования `bit`. Биты вне 0..5 дают `false`.
    pub fn has_equipment(&self, bit: u8) -> bool {
        is_known_equipment_bit(bit) && self.equipment & bit_mask(bit) != 0
    }

    /// Включить (`true`) или выключить (`false`) бит оборудования.
    ///
    /// Паники нет: биты 6-7 игнорируются, они не имеют известных устройств.
    pub fn set_equipment(&mut self, bit: u8, on: bool) {
        if !is_known_equipment_bit(bit) {
            return;
        }
        if on {
            self.equipment |= bit_mask(bit);
        } else {
            self.equipment &= !bit_mask(bit);
        }
    }
}

/// Длина имени 1..=7 и все байты ASCII (< 0x80).
pub fn validate_name(name: &str) -> Result<(), CommanderError> {
    if !(NAME_MIN_LEN..=NAME_MAX_LEN).contains(&name.len()) {
        return Err(CommanderError::BadName);
    }
    if !name.is_ascii() {
        return Err(CommanderError::BadName);
    }
    Ok(())
}

/// Известный бит `equipment` (0..5).
pub fn is_known_equipment_bit(bit: u8) -> bool {
    bit <= EQUIP_ESCAPE_POD
}

/// Маска бита `equipment`; для битов 6-7 — 0.
fn bit_mask(bit: u8) -> u8 {
    if is_known_equipment_bit(bit) {
        1u8 << bit
    } else {
        0
    }
}

/// Допустимая вместимость трюма: только 20 т или 35 т.
pub fn is_valid_capacity(capacity: u8) -> bool {
    capacity == STANDARD_CAPACITY || capacity == EXTENDED_CAPACITY
}
