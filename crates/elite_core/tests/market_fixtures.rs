//! Проверки рынка против независимой модели `TT151`/`GVL`/`var`/`TNPR`.
//!
//! Фикстура `market_expected.rs` получена отдельной Python-моделью 6502-
//! арифметики; она не генерируется кодом Rust под тестом.

#[allow(clippy::type_complexity)]
#[path = "data/market_expected.rs"]
mod expected;

use elite_core::market::{
    transaction_total, CargoHold, Market, TradeError, Wallet, ITEMS, ITEM_COUNT,
    SPECIAL_CARGO_LIMIT,
};
use elite_core::rng::Rng;

#[test]
fn item_table_matches_reference() {
    assert_eq!(ITEMS.len(), ITEM_COUNT);
    for (i, &(base_price, byte1, base_quantity, mask)) in expected::ITEM_TABLE.iter().enumerate() {
        let item = &ITEMS[i];
        assert_eq!(item.base_price, base_price, "item {i}: base price");
        assert_eq!(item.factor_byte(), byte1, "item {i}: byte #1");
        assert_eq!(item.base_quantity, base_quantity, "item {i}: quantity");
        assert_eq!(item.mask, mask, "item {i}: mask");
    }
}

#[test]
fn prices_and_availability_match_reference() {
    for &(economy, qq26, prices, availability) in expected::MARKET_CASES.iter() {
        let market = Market::from_qq26(economy, qq26);
        assert_eq!(market.economy(), economy & 7, "economy");
        assert_eq!(market.qq26(), qq26, "QQ26");

        for item in 0..ITEM_COUNT {
            assert_eq!(
                market.price_byte(item),
                prices[item],
                "economy {economy}, QQ26 {qq26}, item {item}: price"
            );
            assert_eq!(
                market.unit_price_tenths(item),
                u16::from(prices[item]) * 4,
                "economy {economy}, QQ26 {qq26}, item {item}: price*4"
            );
            assert_eq!(
                market.availability(item),
                availability[item],
                "economy {economy}, QQ26 {qq26}, item {item}: availability"
            );
        }
    }
}

#[test]
fn market_generation_uses_first_dornd_byte() {
    let mut rng = Rng::with_default_seed();
    let market = Market::generate(&mut rng, 5);

    // Первый DORND от DEFAULT_SEED даёт A = 192 (см. T01-тест).
    assert_eq!(market.qq26(), 192);
    assert_eq!(market, Market::from_qq26(5, 192));
}

#[test]
fn alien_items_are_never_available() {
    for economy in 0..=7u8 {
        for qq26 in 0..=255u8 {
            let market = Market::from_qq26(economy, qq26);
            assert_eq!(
                market.availability(16),
                0,
                "alien items at economy {economy}, QQ26 {qq26}"
            );
        }
    }
}

#[test]
fn availability_and_price_invariants() {
    for economy in 0..=7u8 {
        for qq26 in [0u8, 1, 0x55, 0xAA, 0xFF] {
            let market = Market::from_qq26(economy, qq26);
            for item in 0..ITEM_COUNT {
                assert!(
                    market.availability(item) <= 63,
                    "availability > 63 at item {item}"
                );
                assert!(
                    market.unit_price_tenths(item) <= 1020,
                    "unit price overflows u16 at item {item}"
                );
            }
        }
    }
}

#[test]
fn buy_success_updates_stock_cargo_and_cash() {
    // Lave, economy 5, QQ26 = 0: Food price byte 9 (3.6 Cr), availability 16.
    let mut market = Market::from_qq26(5, 0);
    let mut hold = CargoHold::standard();
    let mut wallet = Wallet::new(1000); // 100.0 Cr

    let total = market.buy(&mut hold, &mut wallet, 0, 3).unwrap();
    assert_eq!(total, 108); // 3 * 9 * 4
    assert_eq!(wallet.cash(), 892);
    assert_eq!(hold.amount(0), 3);
    assert_eq!(market.availability(0), 13);
}

#[test]
fn buy_rejects_no_stock_no_cash_no_space_and_bad_item() {
    // Нет на складе: Food доступен 16, просим 17.
    let mut market = Market::from_qq26(5, 0);
    let mut hold = CargoHold::standard();
    let mut wallet = Wallet::new(1000);
    assert_eq!(
        market.buy(&mut hold, &mut wallet, 0, 17),
        Err(TradeError::NoStock)
    );
    assert_eq!(wallet.cash(), 1000);
    assert_eq!(hold.amount(0), 0);
    assert_eq!(market.availability(0), 16);

    // Нет денег: 10 * 9 * 4 = 360, а в кошельке 100.
    let mut poor = Wallet::new(100);
    assert_eq!(
        market.buy(&mut hold, &mut poor, 0, 10),
        Err(TradeError::NoCash)
    );
    assert_eq!(poor.cash(), 100);
    assert_eq!(hold.amount(0), 0);

    // Нет места: 20 т minerals заполняют стандартный трюм.
    let mut full = CargoHold::standard();
    assert!(full.add(12, 20));
    assert_eq!(
        market.buy(&mut full, &mut wallet, 1, 1),
        Err(TradeError::NoSpace)
    );

    assert_eq!(
        market.buy(&mut hold, &mut wallet, ITEM_COUNT, 1),
        Err(TradeError::InvalidItem)
    );
}

#[test]
fn cargo_limits_match_tnpr() {
    let standard = CargoHold::standard();
    assert!(standard.can_add(0, 20));
    assert!(!standard.can_add(0, 21));

    let extended = CargoHold::extended();
    assert!(extended.can_add(0, 35));
    assert!(!extended.can_add(0, 36));

    // Товары 13..16 имеют отдельный предел 200 единиц.
    let mut special = CargoHold::standard();
    assert!(special.can_add(13, 199));
    assert!(!special.can_add(13, SPECIAL_CARGO_LIMIT));
    assert!(special.add(13, 199));
    assert_eq!(special.amount(13), 199);
    assert!(!special.can_add(13, 1));
    assert!(!special.can_add(14, 200));

    // Тоннажные товары не влияют на лимит золота.
    let mut mixed = CargoHold::standard();
    assert!(mixed.add(0, 20));
    assert!(mixed.can_add(13, 199));
}

#[test]
fn sell_all_uses_market_price_and_clears_cargo() {
    let market = Market::from_qq26(5, 0);
    let mut hold = CargoHold::standard();
    let mut wallet = Wallet::new(1000);
    assert!(hold.add(0, 3));

    let total = market.sell_all(&mut hold, &mut wallet, 0).unwrap();
    assert_eq!(total, 108);
    assert_eq!(wallet.cash(), 1108);
    assert_eq!(hold.amount(0), 0);
    // TT210 не увеличивает AVL после продажи.
    assert_eq!(market.availability(0), 16);
}

#[test]
fn sell_rejects_empty_cargo_and_bad_item() {
    let market = Market::from_qq26(5, 0);
    let mut hold = CargoHold::standard();
    let mut wallet = Wallet::new(1000);

    assert_eq!(
        market.sell_all(&mut hold, &mut wallet, 0),
        Err(TradeError::NoCargo)
    );
    assert_eq!(wallet.cash(), 1000);
    assert_eq!(
        market.sell_all(&mut hold, &mut wallet, ITEM_COUNT),
        Err(TradeError::InvalidItem)
    );
}

#[test]
fn transaction_total_matches_gcash_16bit_wrap() {
    assert_eq!(transaction_total(0, 9), 0);
    assert_eq!(transaction_total(3, 9), 108);
    assert_eq!(transaction_total(128, 128), 0); // 128*128*4 = 65536 -> 0
    assert_eq!(transaction_total(199, 92), 7696); // 199*92*4 mod 65536
    assert_eq!(transaction_total(255, 255), 63492);
}

#[test]
fn wallet_debit_is_atomic_and_credit_adds() {
    let mut wallet = Wallet::new(1000);
    assert!(wallet.debit(108));
    assert_eq!(wallet.cash(), 892);
    assert!(!wallet.debit(893));
    assert_eq!(wallet.cash(), 892);
    assert!(wallet.debit(0));
    assert_eq!(wallet.cash(), 892);
    wallet.credit(8);
    assert_eq!(wallet.cash(), 900);
}

#[test]
fn cargo_total_tonnes_excludes_special_items() {
    let mut hold = CargoHold::standard();
    assert!(hold.add(0, 3)); // food
    assert!(hold.add(1, 4)); // textiles
    assert!(hold.add(12, 5)); // minerals
    assert!(hold.add(13, 7)); // gold (kg)
    assert_eq!(hold.total_tonnes(), 12);
    assert_eq!(hold.amounts()[0], 3);
    assert!(hold.remove(0, 3));
    assert_eq!(hold.total_tonnes(), 9);
}
