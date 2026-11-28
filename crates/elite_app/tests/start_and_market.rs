//! T04: старт игры и экран рынка на реальных данных T01–T03.

use elite_app::game::{credits_text, galaxy, system_label, Game, LAVE_SYSTEM, SYSTEM_COUNT};
use elite_app::nav::light_years_text;
use elite_core::market::{Market, ITEMS};
use elite_core::universe::{LAVE_X, LAVE_Y};

#[test]
fn new_game_starts_in_lave_with_jameson() {
    let game = Game::new();
    let commander = game.commander();

    assert_eq!(commander.name, "JAMESON");
    assert_eq!(commander.galaxy, 0);
    assert_eq!((commander.system_x, commander.system_y), (LAVE_X, LAVE_Y));
    assert_eq!(game.current_system_number(), LAVE_SYSTEM);
    assert_eq!(game.current_system().number, LAVE_SYSTEM);

    let data = game.current_system().data;
    assert_eq!(data.economy, 5);
    assert_eq!(data.government, 3);
    assert_eq!(data.tech_level, 4);
    assert_eq!(game.current_system().tech_level_display(), 5);
    assert_eq!(data.population, 25);

    assert_eq!(commander.cash_tenths, 1000);
    assert_eq!(commander.fuel, 70);
    assert_eq!(commander.cargo.total_tonnes(), 0);
    assert_eq!(commander.cargo.capacity(), 20);
}

#[test]
fn start_market_is_gvl_with_qq26_zero() {
    let game = Game::new();
    let expected = Market::from_qq26(5, 0);

    assert_eq!(game.market(), &expected);
    assert_eq!(game.market().qq26(), 0);
    assert_eq!(game.market().economy(), 5);

    // Проверка конкретных чисел TT151/GVL для Lave при QQ26 = 0.
    assert_eq!(game.market().price_byte(0), 9);
    assert_eq!(game.market().unit_price_tenths(0), 36);
    assert_eq!(game.market().availability(0), 16);
    assert_eq!(game.market().availability(3), 0);
    assert_eq!(ITEMS.len(), 17);
}

#[test]
fn galaxy_table_has_256_unique_systems() {
    let systems = galaxy();
    assert_eq!(systems.len(), SYSTEM_COUNT);

    let mut coordinates: Vec<(u8, u8)> = systems.iter().map(|info| (info.x, info.y)).collect();
    coordinates.sort_unstable();
    coordinates.dedup();
    assert_eq!(coordinates.len(), SYSTEM_COUNT);

    let lave = systems[usize::from(LAVE_SYSTEM)];
    assert_eq!((lave.x, lave.y), (LAVE_X, LAVE_Y));
    assert_eq!(system_label(LAVE_SYSTEM), "Lave (system 7)");
    assert_eq!(system_label(55), "system 55");
}

#[test]
fn status_market_and_nav_texts_use_real_data() {
    let game = Game::new();

    let status = game.status_text();
    assert!(status.contains("JAMESON"));
    assert!(status.contains("Lave (system 7)"));
    assert!(status.contains("(20, 173)"));
    assert!(status.contains("экономика 5"));
    assert!(status.contains("правительство 3"));
    assert!(status.contains("tech level 5"));
    assert!(status.contains("наличные 100.0 Cr"));
    assert!(status.contains("топливо 7.0 ly"));
    assert!(status.contains("трюм 0/20 т"));
    assert!(status.contains("юридический статус 0"));
    assert!(status.contains("уничтожено кораблей 0"));

    let market = game.market_text();
    assert!(market.contains("QQ26 = 0"));
    assert!(market.contains("Food"));
    assert!(market.contains("3.6 Cr"));
    assert!(market.contains("Slaves"));

    let nav = game.navigation_text();
    assert!(nav.contains("топливо 7.0 ly"));
    assert!(nav.contains("system 55"));
    assert!(nav.contains("3.6 ly"));
}

#[test]
fn number_formatting_is_integer_only() {
    assert_eq!(credits_text(1000), "100.0");
    assert_eq!(credits_text(72), "7.2");
    assert_eq!(credits_text(5), "0.5");
    assert_eq!(credits_text(0), "0.0");
    assert_eq!(light_years_text(70), "7.0 ly");
    assert_eq!(light_years_text(36), "3.6 ly");
}
