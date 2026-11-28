//! T04: покупка/продажа через `Market::buy`/`Market::sell_all` и реальные отказы.

use elite_app::game::Game;
use elite_app::{execute, parse};
use elite_core::market::TradeError;

#[test]
fn buy_changes_cash_cargo_and_stock() {
    let mut game = Game::new();
    let price = game.market().unit_price_tenths(0);
    assert_eq!(price, 36);

    let paid = game.buy(0, 2).expect("two tonnes of Food are available");
    assert_eq!(paid, 72);
    assert_eq!(game.commander().cash_tenths, 1000 - 72);
    assert_eq!(game.commander().cargo.amount(0), 2);
    assert_eq!(game.commander().cargo.total_tonnes(), 2);
    assert_eq!(game.market().availability(0), 16 - 2);
}

#[test]
fn buy_rejects_missing_stock_without_changes() {
    let mut game = Game::new();
    let before = game.clone();

    // Slaves (3) и Computers (7) на Lave имеют AVL = 0.
    assert_eq!(game.market().availability(3), 0);
    assert_eq!(game.buy(3, 1), Err(TradeError::NoStock));
    assert_eq!(game, before);
}

#[test]
fn buy_checks_space_before_cash_like_tt219() {
    let mut game = Game::new();
    game.buy(1, 15)
        .expect("15 t of Textiles fit into 20 t hold");
    assert_eq!(game.commander().cargo.total_tonnes(), 15);

    let cash_before = game.commander().cash_tenths;
    // 6 т не влезают: 6 + 15 + 1 = 22 не меньше CRGO = 22; проверка места
    // стоит до проверки денег, поэтому именно NoSpace.
    assert_eq!(game.buy(0, 6), Err(TradeError::NoSpace));
    assert_eq!(game.commander().cash_tenths, cash_before);
    assert_eq!(game.commander().cargo.total_tonnes(), 15);
}

#[test]
fn buy_rejects_missing_cash_without_changes() {
    let mut game = Game::new();
    let before = game.clone();

    // Luxuries: 236 * 4 = 94.4 Cr за единицу; 10 единиц стоят 944 Cr, денег 100.
    assert_eq!(game.buy(5, 10), Err(TradeError::NoCash));
    assert_eq!(game, before);
}

#[test]
fn buy_rejects_invalid_item() {
    let mut game = Game::new();
    let before = game.clone();
    assert_eq!(game.buy(17, 1), Err(TradeError::InvalidItem));
    assert_eq!(game, before);
}

#[test]
fn sell_all_credits_cash_and_does_not_restore_avl() {
    let mut game = Game::new();
    game.buy(0, 2).expect("buy Food");
    let stock_after_buy = game.market().availability(0);

    let earned = game.sell(0).expect("Food is in the hold");
    assert_eq!(earned, 72);
    assert_eq!(game.commander().cash_tenths, 1000);
    assert_eq!(game.commander().cargo.amount(0), 0);
    assert_eq!(game.commander().cargo.total_tonnes(), 0);
    // TT210 в кассетной версии не возвращает товар в AVL.
    assert_eq!(game.market().availability(0), stock_after_buy);
}

#[test]
fn sell_rejects_empty_hold() {
    let mut game = Game::new();
    let before = game.clone();
    assert_eq!(game.sell(0), Err(TradeError::NoCargo));
    assert_eq!(game, before);
}

#[test]
fn commands_report_real_trade_errors() {
    let mut game = Game::new();

    let bought = execute(&mut game, &parse("buy 0 2").unwrap());
    assert!(bought.text.contains("Куплено"));
    assert!(bought.text.contains("7.2 Cr"));

    let no_stock = execute(&mut game, &parse("buy 3 1").unwrap());
    assert!(no_stock.text.contains("Отказ: на складе только 0"));
    assert!(!no_stock.quit);

    let no_hold = execute(&mut game, &parse("sell 4").unwrap());
    assert!(no_hold.text.contains("Отказ: этого товара нет в трюме."));

    let sold = execute(&mut game, &parse("sell 0").unwrap());
    assert!(sold.text.contains("Продано 2 t Food"));
    assert!(sold.text.contains("TT210"));
}

#[test]
fn parser_rejects_bad_arguments_with_explanations() {
    assert!(parse("").is_err());
    assert!(parse("dance").is_err());
    assert!(parse("buy").is_err());
    assert!(parse("buy 0").is_err());
    assert!(parse("buy 0 0").is_err());
    assert!(parse("buy 17 1").is_err());
    assert!(parse("jump 256").is_err());
    assert!(parse("jump").is_err());
    assert!(parse("save").is_err());
    assert!(parse("load").is_err());

    let help = execute(&mut Game::new(), &parse("?").unwrap());
    assert!(help.text.contains("jump <система>"));
    assert!(help.text.contains("quit"));
}
