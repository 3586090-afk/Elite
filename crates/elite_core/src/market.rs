//! Рынок Elite: таблица товаров, цены, наличие, трюм и наличные.
//!
//! Источники (BBC/6502, `library/common/main/`):
//! - `variable/qq23.asm` — 17 товаров, по 4 байта на товар;
//! - `subroutine/var.asm` — `QQ19+3 = economy * |economic_factor|`;
//! - `subroutine/gvl.asm` — наличие `AVL` и случайный `QQ26` через `DORND`;
//! - `subroutine/tt151.asm` — цена `QQ24` и наличие `QQ25`;
//! - `subroutine/tnpr.asm` — проверка места в трюме;
//! - `subroutine/gcash.asm`, `lcash.asm`, `mcash.asm` — итог сделки и CASH;
//! - `subroutine/tt219.asm` — покупка; `subroutine/tt210.asm` — продажа.

use crate::rng::Rng;

/// Число товаров в таблице `QQ23` (0..16).
pub const ITEM_COUNT: usize = 17;

/// Максимальное наличие: `GVL` делает `AND %00111111`.
pub const MAX_AVAILABILITY: u8 = 63;

/// Предел для товаров в кг/г/alien items: `tnpr.asm` сравнивает с 200.
pub const SPECIAL_CARGO_LIMIT: u8 = 200;

/// Стандартный трюм: 20 т (в `CRGO` хранится 22).
pub const STANDARD_CAPACITY: u8 = 20;

/// Большой трюм: 35 т (в `CRGO` хранится 37).
pub const EXTENDED_CAPACITY: u8 = 35;

/// Единица измерения товара (биты 5-6 байта #1 `QQ23`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Tonne,
    Kilogram,
    Gram,
}

impl Unit {
    pub fn label(self) -> &'static str {
        match self {
            Unit::Tonne => "t",
            Unit::Kilogram => "kg",
            Unit::Gram => "g",
        }
    }

    /// Биты 5-6 байта #1: 0 = т, 1 = кг, 2 = г.
    pub fn bits(self) -> u8 {
        match self {
            Unit::Tonne => 0,
            Unit::Kilogram => 0x20,
            Unit::Gram => 0x40,
        }
    }
}

/// Одна запись `QQ23`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item {
    pub name: &'static str,
    pub unit: Unit,
    pub base_price: u8,
    pub economic_factor: i8,
    pub base_quantity: u8,
    pub mask: u8,
}

impl Item {
    /// Байт #1 `QQ23`: знак factor в бите 7, unit в битах 5-6, |factor| в битах 0-4.
    pub fn factor_byte(&self) -> u8 {
        let sign = if self.economic_factor < 0 { 0x80 } else { 0 };
        sign | self.unit.bits() | self.economic_factor.unsigned_abs()
    }

    pub fn factor_abs(&self) -> u8 {
        self.economic_factor.unsigned_abs()
    }
}

/// Таблица `QQ23` для cassette-версии (17 товаров, включая Alien items).
pub const ITEMS: [Item; ITEM_COUNT] = [
    Item {
        name: "Food",
        unit: Unit::Tonne,
        base_price: 19,
        economic_factor: -2,
        base_quantity: 6,
        mask: 0x01,
    },
    Item {
        name: "Textiles",
        unit: Unit::Tonne,
        base_price: 20,
        economic_factor: -1,
        base_quantity: 10,
        mask: 0x03,
    },
    Item {
        name: "Radioactives",
        unit: Unit::Tonne,
        base_price: 65,
        economic_factor: -3,
        base_quantity: 2,
        mask: 0x07,
    },
    Item {
        name: "Slaves",
        unit: Unit::Tonne,
        base_price: 40,
        economic_factor: -5,
        base_quantity: 226,
        mask: 0x1F,
    },
    Item {
        name: "Liquor/Wines",
        unit: Unit::Tonne,
        base_price: 83,
        economic_factor: -5,
        base_quantity: 251,
        mask: 0x0F,
    },
    Item {
        name: "Luxuries",
        unit: Unit::Tonne,
        base_price: 196,
        economic_factor: 8,
        base_quantity: 54,
        mask: 0x03,
    },
    Item {
        name: "Narcotics",
        unit: Unit::Tonne,
        base_price: 235,
        economic_factor: 29,
        base_quantity: 8,
        mask: 0x78,
    },
    Item {
        name: "Computers",
        unit: Unit::Tonne,
        base_price: 154,
        economic_factor: 14,
        base_quantity: 56,
        mask: 0x03,
    },
    Item {
        name: "Machinery",
        unit: Unit::Tonne,
        base_price: 117,
        economic_factor: 6,
        base_quantity: 40,
        mask: 0x07,
    },
    Item {
        name: "Alloys",
        unit: Unit::Tonne,
        base_price: 78,
        economic_factor: 1,
        base_quantity: 17,
        mask: 0x1F,
    },
    Item {
        name: "Firearms",
        unit: Unit::Tonne,
        base_price: 124,
        economic_factor: 13,
        base_quantity: 29,
        mask: 0x07,
    },
    Item {
        name: "Furs",
        unit: Unit::Tonne,
        base_price: 176,
        economic_factor: -9,
        base_quantity: 220,
        mask: 0x3F,
    },
    Item {
        name: "Minerals",
        unit: Unit::Tonne,
        base_price: 32,
        economic_factor: -1,
        base_quantity: 53,
        mask: 0x03,
    },
    Item {
        name: "Gold",
        unit: Unit::Kilogram,
        base_price: 97,
        economic_factor: -1,
        base_quantity: 66,
        mask: 0x07,
    },
    Item {
        name: "Platinum",
        unit: Unit::Kilogram,
        base_price: 171,
        economic_factor: -2,
        base_quantity: 55,
        mask: 0x1F,
    },
    Item {
        name: "Gem-Stones",
        unit: Unit::Gram,
        base_price: 45,
        economic_factor: -1,
        base_quantity: 250,
        mask: 0x0F,
    },
    Item {
        name: "Alien items",
        unit: Unit::Tonne,
        base_price: 53,
        economic_factor: 15,
        base_quantity: 192,
        mask: 0x07,
    },
];

/// Состояние рынка системы: экономика, `QQ26` и массив `AVL`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Market {
    economy: u8,
    qq26: u8,
    availability: [u8; ITEM_COUNT],
}

impl Market {
    /// `GVL`: один вызов `DORND`, его A становится `QQ26`, затем расчёт `AVL`.
    pub fn generate(rng: &mut Rng, economy: u8) -> Self {
        let qq26 = rng.dornd().a;
        Self::from_qq26(economy, qq26)
    }

    /// Расчёт наличия по `GVL`/`var` для заданных economy и `QQ26`.
    ///
    /// Alien items (16) остаются с нулём: `var` обнуляет `AVL+16` на каждой
    /// итерации, а цикл `GVL` доходит только до товара 15.
    pub fn from_qq26(economy: u8, qq26: u8) -> Self {
        let economy = economy & 7;
        let mut availability = [0u8; ITEM_COUNT];

        for (index, item) in ITEMS.iter().take(ITEM_COUNT - 1).enumerate() {
            let delta = economy.wrapping_mul(item.factor_abs());
            let mut value = item.base_quantity.wrapping_add(qq26 & item.mask);

            // GVL: отрицательный factor прибавляет economy*|factor|,
            // положительный — вычитает.
            value = if item.economic_factor < 0 {
                value.wrapping_add(delta)
            } else {
                value.wrapping_sub(delta)
            };

            // GVL: BPL; если установлен бит 7 (отрицательный результат), то 0.
            if value & 0x80 != 0 {
                value = 0;
            }

            availability[index] = value & MAX_AVAILABILITY;
        }

        Self {
            economy,
            qq26,
            availability,
        }
    }

    pub fn economy(&self) -> u8 {
        self.economy
    }

    pub fn qq26(&self) -> u8 {
        self.qq26
    }

    /// `QQ25`: сколько единиц товара доступно для покупки.
    pub fn availability(&self, item: usize) -> u8 {
        assert!(item < ITEM_COUNT, "market item out of range");
        self.availability[item]
    }

    /// `QQ24` из `TT151`: цена в «четвёрках» десятых кредита.
    ///
    /// Точная 8-битная арифметика: `base + (QQ26 & mask)` и затем
    /// `± economy*|factor|`, с переполнением по модулю 256.
    pub fn price_byte(&self, item: usize) -> u8 {
        assert!(item < ITEM_COUNT, "market item out of range");
        let item = &ITEMS[item];
        let delta = self.economy.wrapping_mul(item.factor_abs());
        let mut price = item.base_price.wrapping_add(self.qq26 & item.mask);

        price = if item.economic_factor < 0 {
            price.wrapping_sub(delta)
        } else {
            price.wrapping_add(delta)
        };
        price
    }

    /// Цена одной единицы в десятых кредита: `QQ24 * 4`.
    pub fn unit_price_tenths(&self, item: usize) -> u16 {
        u16::from(self.price_byte(item)) * 4
    }

    /// Покупка `qty` единиц товара. Порядок проверок как в `TT219`:
    /// наличие, место в трюме, деньги.
    pub fn buy(
        &mut self,
        hold: &mut CargoHold,
        wallet: &mut Wallet,
        item: usize,
        qty: u8,
    ) -> Result<u16, TradeError> {
        if item >= ITEM_COUNT {
            return Err(TradeError::InvalidItem);
        }
        if qty > self.availability[item] {
            return Err(TradeError::NoStock);
        }
        if !hold.can_add(item, qty) {
            return Err(TradeError::NoSpace);
        }

        let total = transaction_total(qty, self.price_byte(item));
        if !wallet.debit(total) {
            return Err(TradeError::NoCash);
        }

        hold.add(item, qty);
        self.availability[item] -= qty;
        Ok(total)
    }

    /// Продажа всего запаса товара (cassette-версия: всё или ничего).
    ///
    /// `TT210` не увеличивает `AVL` после продажи; цена берётся из `TT151`.
    pub fn sell_all(
        &self,
        hold: &mut CargoHold,
        wallet: &mut Wallet,
        item: usize,
    ) -> Result<u16, TradeError> {
        if item >= ITEM_COUNT {
            return Err(TradeError::InvalidItem);
        }

        let qty = hold.amount(item);
        if qty == 0 {
            return Err(TradeError::NoCargo);
        }

        let total = transaction_total(qty, self.price_byte(item));
        wallet.credit(total);
        hold.remove(item, qty);
        Ok(total)
    }
}

/// `GCASH`: `(Y X) = P * Q * 4`, 16-битный результат с переполнением.
pub fn transaction_total(qty: u8, price_byte: u8) -> u16 {
    (u16::from(qty) * u16::from(price_byte)).wrapping_mul(4)
}

/// Трюм: `QQ20` (17 байт) и вместимость.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CargoHold {
    capacity: u8,
    amounts: [u8; ITEM_COUNT],
}

impl CargoHold {
    pub fn new(capacity: u8) -> Self {
        Self {
            capacity,
            amounts: [0; ITEM_COUNT],
        }
    }

    pub fn standard() -> Self {
        Self::new(STANDARD_CAPACITY)
    }

    pub fn extended() -> Self {
        Self::new(EXTENDED_CAPACITY)
    }

    /// Собрать трюм из сохранённого массива `QQ20`.
    ///
    /// Вместимость допускает только 20 т и 35 т; тоннажные товары 0..12 не
    /// должны превышать вместимость, товары 13..16 — предел 200 из `tnpr`.
    /// Паники нет: проверка идёт до записи.
    pub fn from_amounts(capacity: u8, amounts: [u8; ITEM_COUNT]) -> Result<Self, CargoError> {
        if capacity != STANDARD_CAPACITY && capacity != EXTENDED_CAPACITY {
            return Err(CargoError::BadCapacity);
        }

        let mut total: u16 = 0;
        for &amount in amounts.iter().take(13) {
            total += u16::from(amount);
        }
        if total > u16::from(capacity) {
            return Err(CargoError::Overloaded);
        }

        for &amount in amounts.iter().skip(13) {
            if amount >= SPECIAL_CARGO_LIMIT {
                return Err(CargoError::SpecialLimit);
            }
        }

        Ok(Self { capacity, amounts })
    }

    pub fn capacity(&self) -> u8 {
        self.capacity
    }

    pub fn amount(&self, item: usize) -> u8 {
        assert!(item < ITEM_COUNT, "cargo item out of range");
        self.amounts[item]
    }

    pub fn amounts(&self) -> [u8; ITEM_COUNT] {
        self.amounts
    }

    /// Сумма тоннажных товаров 0..12 (без золота, платины, камней, alien).
    pub fn total_tonnes(&self) -> u16 {
        self.amounts[..=12]
            .iter()
            .map(|&amount| u16::from(amount))
            .sum()
    }

    /// `tnpr`: есть ли место под `qty` единиц товара.
    ///
    /// Для тонн `tnpr` прибавляет 1 (перенос), поэтому сравнивается
    /// `qty + total + 1 < CRGO`, где `CRGO = capacity + 2`.
    /// Для товаров 13..16 действует отдельный предел 200 единиц.
    pub fn can_add(&self, item: usize, qty: u8) -> bool {
        assert!(item < ITEM_COUNT, "cargo item out of range");

        if item > 12 {
            qty.wrapping_add(self.amounts[item]) < SPECIAL_CARGO_LIMIT
        } else {
            let total = u16::from(qty) + self.total_tonnes() + 1;
            (total & 0xFF) < u16::from(self.capacity) + 2
        }
    }

    pub fn add(&mut self, item: usize, qty: u8) -> bool {
        if !self.can_add(item, qty) {
            return false;
        }
        self.amounts[item] = self.amounts[item].wrapping_add(qty);
        true
    }

    pub fn remove(&mut self, item: usize, qty: u8) -> bool {
        assert!(item < ITEM_COUNT, "cargo item out of range");
        if qty > self.amounts[item] {
            return false;
        }
        self.amounts[item] -= qty;
        true
    }
}

/// Кошелёк: `CASH` в десятых кредита (100 Cr = 1000).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wallet {
    cash_tenths: u32,
}

impl Wallet {
    pub const fn new(cash_tenths: u32) -> Self {
        Self { cash_tenths }
    }

    pub fn cash(&self) -> u32 {
        self.cash_tenths
    }

    /// `LCASH`: списать сумму, только если денег достаточно.
    pub fn debit(&mut self, amount: u16) -> bool {
        if self.cash_tenths < u32::from(amount) {
            return false;
        }
        self.cash_tenths -= u32::from(amount);
        true
    }

    /// `MCASH`: добавить сумму.
    pub fn credit(&mut self, amount: u16) {
        self.cash_tenths = self.cash_tenths.wrapping_add(u32::from(amount));
    }
}

/// Ошибка сборки трюма из сохранённого массива `QQ20`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CargoError {
    /// Вместимость не 20 и не 35.
    BadCapacity,
    /// Сумма тоннажных товаров 0..12 больше вместимости.
    Overloaded,
    /// Товар 13..16 достигает предела 200 из `tnpr`.
    SpecialLimit,
}

/// Ошибка сделки; соответствует веткам отказа `TT219`/`TT210`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TradeError {
    InvalidItem,
    NoStock,
    NoSpace,
    NoCash,
    NoCargo,
}
