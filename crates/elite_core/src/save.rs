//! Собственный формат сохранений v1.
//!
//! Формат **не** совместим с оригинальным `NA%`/`NA2%`: он свой, компактный и
//! проверяемый. Совпадение с оригиналом — только по смыслу полей и значениям
//! по умолчанию.
//!
//! ```text
//! 0  4  magic "ELRS"
//! 4  1  version = 1
//! 5  2  payload_len u16 (little-endian)
//! 7  N  payload
//! 7+N 4 checksum u32 (little-endian, FNV-1a по байтам 0..7+N)
//! ```
//!
//! Payload:
//!
//! ```text
//! 1  name_len, name bytes (ASCII, 1..=7)
//! 1  galaxy
//! 1  system_x
//! 1  system_y
//! 4  cash_tenths u32
//! 1  fuel
//! 1  cargo_capacity (20/35)
//! 17 cargo amounts
//! 4  lasers
//! 1  missiles
//! 1  legal_status
//! 2  kills u16
//! 1  equipment
//! 1  save_count
//! ```
//!
//! `payload_len = 37 + name_len`, то есть 38..=44.

use crate::commander::{validate_name, Commander, CommanderError, NAME_MAX_LEN, NAME_MIN_LEN};
use crate::market::{CargoError, CargoHold};

/// Магия файла: `b"ELRS"`.
pub const MAGIC: [u8; 4] = *b"ELRS";
/// Версия формата v1.
pub const FORMAT_VERSION: u8 = 1;

/// Размер заголовка: magic + version + payload_len.
pub const HEADER_LEN: usize = 4 + 1 + 2;
/// Размер trailer с контрольной суммой.
pub const CHECKSUM_LEN: usize = 4;
/// Фиксированная часть payload без имени и байта длины имени.
pub const PAYLOAD_FIXED_LEN: usize = 36;

/// Минимальная длина payload: `37 + 1`.
pub const PAYLOAD_MIN_LEN: usize = 38;
/// Максимальная длина payload: `37 + 7`.
pub const PAYLOAD_MAX_LEN: usize = 44;

/// База FNV-1a (32 бита).
pub const FNV_OFFSET_BASIS: u32 = 0x811c_9dc5;
/// Простое число FNV-1a (32 бита).
pub const FNV_PRIME: u32 = 0x0100_0193;

/// Контрольная сумма файла: FNV-1a 32 бита по байтам `bytes`.
pub fn checksum(bytes: &[u8]) -> u32 {
    let mut hash = FNV_OFFSET_BASIS;
    for &byte in bytes {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

/// Ошибка чтения или сборки файла сохранения.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveError {
    /// Байты 0..4 не равны `ELRS`.
    BadMagic,
    /// Версия не равна 1.
    UnsupportedVersion,
    /// Файл короче заголовка, payload или checksum.
    Truncated,
    /// `payload_len` вне 38..=44 или не сходится с `name_len`.
    BadLength,
    /// Контрольная сумма не совпадает с содержимым.
    BadChecksum,
    /// Payload читается, но состояние командира невалидно.
    BadCommander(CommanderError),
}

/// Сохранённая игра: состояние одного командира.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveGame {
    pub commander: Commander,
}

impl SaveGame {
    /// Собрать объект сохранения, проверяя состояние командира.
    pub fn new(commander: Commander) -> Result<Self, SaveError> {
        commander.validate().map_err(SaveError::BadCommander)?;
        Ok(Self { commander })
    }

    /// Закодировать файл формата v1. Кодирование детерминировано.
    pub fn to_bytes(&self) -> Vec<u8> {
        let payload = self.payload();
        let mut out = Vec::with_capacity(HEADER_LEN + payload.len() + CHECKSUM_LEN);

        out.extend_from_slice(&MAGIC);
        out.push(FORMAT_VERSION);
        out.extend_from_slice(&Self::payload_len_bytes(&payload));
        out.extend_from_slice(&payload);

        let sum = checksum(&out);
        out.extend_from_slice(&sum.to_le_bytes());
        out
    }

    /// Прочитать файл формата v1. Не паникует ни на каком входе.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SaveError> {
        if bytes.len() < HEADER_LEN {
            return Err(SaveError::Truncated);
        }
        if bytes[..4] != MAGIC {
            return Err(SaveError::BadMagic);
        }
        if bytes[4] != FORMAT_VERSION {
            return Err(SaveError::UnsupportedVersion);
        }

        let payload_len = usize::from(u16::from_le_bytes([bytes[5], bytes[6]]));
        if !(PAYLOAD_MIN_LEN..=PAYLOAD_MAX_LEN).contains(&payload_len) {
            return Err(SaveError::BadLength);
        }

        let total_len = HEADER_LEN + payload_len + CHECKSUM_LEN;
        if bytes.len() < total_len {
            return Err(SaveError::Truncated);
        }

        let sum_start = total_len - CHECKSUM_LEN;
        let expected = u32::from_le_bytes([
            bytes[sum_start],
            bytes[sum_start + 1],
            bytes[sum_start + 2],
            bytes[sum_start + 3],
        ]);
        if checksum(&bytes[..sum_start]) != expected {
            return Err(SaveError::BadChecksum);
        }

        Self::decode_payload(&bytes[HEADER_LEN..sum_start])
    }

    /// Payload этого сохранения: 1 байт длины имени + имя + фиксированные поля.
    fn payload(&self) -> Vec<u8> {
        let commander = &self.commander;
        let name = commander.name.as_bytes();

        let mut out = Vec::with_capacity(37 + name.len());
        out.push(name.len() as u8);
        out.extend_from_slice(name);
        out.push(commander.galaxy);
        out.push(commander.system_x);
        out.push(commander.system_y);
        out.extend_from_slice(&commander.cash_tenths.to_le_bytes());
        out.push(commander.fuel);
        out.push(commander.cargo.capacity());
        out.extend_from_slice(&commander.cargo.amounts());
        out.extend_from_slice(&commander.lasers);
        out.push(commander.missiles);
        out.push(commander.legal_status);
        out.extend_from_slice(&commander.kills.to_le_bytes());
        out.push(commander.equipment);
        out.push(commander.save_count);
        out
    }

    fn payload_len_bytes(payload: &[u8]) -> [u8; 2] {
        u16::try_from(payload.len())
            .unwrap_or(u16::MAX)
            .to_le_bytes()
    }

    fn decode_payload(payload: &[u8]) -> Result<Self, SaveError> {
        let name_len_byte = *payload.first().ok_or(SaveError::Truncated)?;
        let name_len = usize::from(name_len_byte);

        if !(NAME_MIN_LEN..=NAME_MAX_LEN).contains(&name_len) {
            return Err(SaveError::BadCommander(CommanderError::BadName));
        }
        if payload.len() != 37 + name_len {
            return Err(SaveError::BadLength);
        }

        let name_bytes = payload.get(1..1 + name_len).ok_or(SaveError::Truncated)?;
        let name = match core::str::from_utf8(name_bytes) {
            Ok(value) => value.to_string(),
            Err(_) => return Err(SaveError::BadCommander(CommanderError::BadName)),
        };
        validate_name(&name).map_err(SaveError::BadCommander)?;

        let mut reader = Reader::new(payload, 1 + name_len);
        let galaxy = reader.u8().ok_or(SaveError::Truncated)?;
        let system_x = reader.u8().ok_or(SaveError::Truncated)?;
        let system_y = reader.u8().ok_or(SaveError::Truncated)?;
        let cash_tenths = reader.u32().ok_or(SaveError::Truncated)?;
        let fuel = reader.u8().ok_or(SaveError::Truncated)?;
        let capacity = reader.u8().ok_or(SaveError::Truncated)?;

        let amounts = reader.bytes(17).ok_or(SaveError::Truncated)?;
        let amounts: [u8; 17] = match amounts.try_into() {
            Ok(values) => values,
            Err(_) => return Err(SaveError::Truncated),
        };

        let lasers = reader.bytes(4).ok_or(SaveError::Truncated)?;
        let lasers: [u8; 4] = match lasers.try_into() {
            Ok(values) => values,
            Err(_) => return Err(SaveError::Truncated),
        };

        let missiles = reader.u8().ok_or(SaveError::Truncated)?;
        let legal_status = reader.u8().ok_or(SaveError::Truncated)?;
        let kills = reader.u16().ok_or(SaveError::Truncated)?;
        let equipment = reader.u8().ok_or(SaveError::Truncated)?;
        let save_count = reader.u8().ok_or(SaveError::Truncated)?;

        let cargo = match CargoHold::from_amounts(capacity, amounts) {
            Ok(hold) => hold,
            Err(CargoError::BadCapacity) => {
                return Err(SaveError::BadCommander(CommanderError::BadCargo));
            }
            Err(CargoError::Overloaded) | Err(CargoError::SpecialLimit) => {
                return Err(SaveError::BadCommander(CommanderError::BadCargo));
            }
        };

        let commander = Commander {
            name,
            galaxy,
            system_x,
            system_y,
            cash_tenths,
            fuel,
            cargo,
            lasers,
            missiles,
            legal_status,
            kills,
            equipment,
            save_count,
        };

        SaveGame::new(commander)
    }
}

/// Последовательный читатель payload. Все выхода за границы — `None`, без паник.
struct Reader<'a> {
    payload: &'a [u8],
    offset: usize,
}

impl<'a> Reader<'a> {
    fn new(payload: &'a [u8], offset: usize) -> Self {
        Self { payload, offset }
    }

    fn bytes(&mut self, len: usize) -> Option<&'a [u8]> {
        let end = self.offset.checked_add(len)?;
        let slice = self.payload.get(self.offset..end)?;
        self.offset = end;
        Some(slice)
    }

    fn u8(&mut self) -> Option<u8> {
        self.bytes(1)?.first().copied()
    }

    fn u16(&mut self) -> Option<u16> {
        let bytes: [u8; 2] = self.bytes(2)?.try_into().ok()?;
        Some(u16::from_le_bytes(bytes))
    }

    fn u32(&mut self) -> Option<u32> {
        let bytes: [u8; 4] = self.bytes(4)?.try_into().ok()?;
        Some(u32::from_le_bytes(bytes))
    }
}
