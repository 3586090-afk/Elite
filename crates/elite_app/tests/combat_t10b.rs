use elite_app::{execute, parse, Game};
use elite_core::combat::AiAction;

#[test]
fn spawn_and_tick_are_deterministic() {
    let mut a = Game::new();
    let first = a.spawn_enemy();
    let mut b = Game::new();
    assert_eq!(first, b.spawn_enemy(), "тот же DORND -> тот же враг");
    assert_eq!(a.tick_combat(), AiAction::Fire { damage: 15 });
}

#[test]
fn equip_buy_and_refusals() {
    let mut game = Game::new();
    game.commander_mut().cash_tenths = 100_000;
    assert!(execute(&mut game, &parse("equip 0").unwrap())
        .text
        .contains("установлено"));
    assert_eq!(game.commander().equipment & 1, 1);
    assert!(execute(&mut game, &parse("equip 0").unwrap())
        .text
        .contains("уже установлено"));
    assert!(execute(&mut game, &parse("equip 9").unwrap())
        .text
        .contains("Неизвестный"));
}

#[test]
fn jump_spawns_enemy() {
    let mut game = Game::new();
    let target = game.reachable_systems().first().unwrap().info.number;
    assert!(game.jump(target).is_ok());
    assert!(game.enemy().is_some());
}
