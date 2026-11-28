//! T04: расстояние по TT111 и прыжок по hyp/tt18.

use elite_app::game::{Game, JumpError};
use elite_app::nav::{distance_units, light_years_text, MAX_RANGE_UNITS};
use elite_core::market::Market;
use elite_core::rng::Rng;

/// Независимая модель `readdistnce`: точная целочисленная сумма квадратов,
/// усечённая до 16 бит (кассетный TT111 складывает старшие байты с переносом),
/// и целая часть корня перебором.
fn reference_distance_units(x0: u8, y0: u8, x1: u8, y1: u8) -> u16 {
    let dx = u32::from(x0.abs_diff(x1));
    let dy = u32::from(y0.abs_diff(y1) >> 1);
    let sum = (dx * dx + dy * dy) & 0xFFFF;

    let mut root: u32 = 0;
    while (root + 1) * (root + 1) <= sum {
        root += 1;
    }
    ((root * 4) & 0xFFFF) as u16
}

#[test]
fn distance_has_tt111_shape() {
    assert_eq!(distance_units(20, 173, 20, 173), 0);
    assert_eq!(distance_units(0, 0, 10, 0), 40);
    assert_eq!(distance_units(0, 0, 0, 10), 20);
    assert_eq!(distance_units(0, 0, 3, 4), 12);

    // Старший байт суммы переполняется по модулю 256, как в кассетном TT111.
    assert_eq!(distance_units(0, 0, 255, 255), 496);

    assert_eq!(MAX_RANGE_UNITS, 70);
    assert_eq!(light_years_text(70), "7.0 ly");
}

#[test]
fn distance_agrees_with_independent_model_for_all_lave_pairs() {
    let game = Game::new();
    let origin = game.current_system();

    for info in game.systems() {
        let expected = reference_distance_units(origin.x, origin.y, info.x, info.y);
        assert_eq!(
            distance_units(origin.x, origin.y, info.x, info.y),
            expected,
            "system {} at ({}, {})",
            info.number,
            info.x,
            info.y
        );
    }
}

#[test]
fn lave_has_six_systems_within_full_tank() {
    let game = Game::new();
    let reachable = game.reachable_systems();

    let numbers: Vec<u8> = reachable.iter().map(|system| system.info.number).collect();
    assert_eq!(numbers, vec![55, 147, 39, 129, 46, 255]);

    let distances: Vec<u16> = reachable
        .iter()
        .map(|system| system.distance_units)
        .collect();
    assert_eq!(distances, vec![36, 36, 44, 56, 68, 68]);
    assert!(distances.windows(2).all(|pair| pair[0] <= pair[1]));
    assert!(distances.iter().all(|&units| units <= 70u16));

    assert_eq!(game.distance_to(55), 36);
    assert_eq!(game.distance_to(LAVE_NUMBER), 0);
}

const LAVE_NUMBER: u8 = 7;

#[test]
fn jump_to_system_55_spends_fuel_and_regenerates_market() {
    let mut game = Game::new();
    let expected_market = Market::generate(&mut Rng::with_default_seed(), 2);

    let outcome = game.jump(55).expect("system 55 is 3.6 ly away");
    assert_eq!(outcome.from, LAVE_NUMBER);
    assert_eq!(outcome.to, 55);
    assert_eq!(outcome.distance_units, 36);
    assert_eq!(outcome.fuel_before, 70);
    assert_eq!(outcome.fuel_after, 34);
    assert_eq!(outcome.market_qq26, 192);

    assert_eq!(game.commander().fuel, 34);
    assert_eq!(game.current_system_number(), 55);
    assert_eq!(
        (game.commander().system_x, game.commander().system_y),
        (13, 186)
    );
    assert_eq!(game.market(), &expected_market);
    assert_eq!(game.market().economy(), 2);
    assert_eq!(game.market().qq26(), 192);
}

#[test]
fn jump_back_from_system_55_would_need_more_fuel_than_left() {
    let mut game = Game::new();
    game.jump(55).expect("first jump succeeds");

    // Ближайшая к 55 система, до которой не хватает 34 единиц топлива.
    let candidate = game
        .systems()
        .iter()
        .find_map(|info| {
            let distance = game.distance_to(info.number);
            (distance > 34 && distance <= MAX_RANGE_UNITS).then_some((info.number, distance))
        })
        .expect("there is at least one system in range 3.4..7.0 ly");

    let before = game.clone();
    assert_eq!(
        game.jump(candidate.0),
        Err(JumpError::NotEnoughFuel {
            distance: candidate.1,
            fuel: 34
        })
    );
    assert_eq!(game, before);
}

#[test]
fn jump_rejects_current_and_distant_systems_without_changes() {
    let mut game = Game::new();
    let before = game.clone();

    assert_eq!(game.jump(LAVE_NUMBER), Err(JumpError::SameSystem));
    assert_eq!(game, before);

    // Система 0 в (2, 90): 17.6 ly, дальше 7.0 ly.
    assert!(game.jump(0).is_err());
    assert_eq!(
        game.jump(0),
        Err(JumpError::OutOfRange {
            distance: 176,
            fuel: 70
        })
    );
    assert_eq!(game, before);
}

#[test]
fn jump_halves_legal_status_on_arrival_like_solar() {
    let mut game = Game::new();
    game.commander_mut().legal_status = 100;

    let outcome = game.jump(55).expect("first jump succeeds");
    assert_eq!(outcome.legal_status_after, 50);
    assert_eq!(game.commander().legal_status, 50);

    // 1 -> 0: логический сдвиг вправо, как `LSR FIST`.
    let mut fresh = Game::new();
    fresh.commander_mut().legal_status = 1;
    fresh.jump(55).expect("jump succeeds");
    assert_eq!(fresh.commander().legal_status, 0);
}

#[test]
fn rejected_jump_leaves_legal_status_untouched() {
    let mut game = Game::new();
    game.commander_mut().legal_status = 64;

    assert_eq!(game.jump(LAVE_NUMBER), Err(JumpError::SameSystem));
    assert_eq!(game.jump(0), Err(JumpError::OutOfRange { .. }));
    assert_eq!(game.commander().legal_status, 64);
}

#[test]
fn jump_text_mentions_reference_range_error() {
    let mut game = Game::new();
    let command = elite_app::parse("jump 0").expect("command parses");
    let outcome = elite_app::execute(&mut game, &command);
    assert!(outcome.text.contains("RANGE?"));
    assert!(!outcome.quit);
}
