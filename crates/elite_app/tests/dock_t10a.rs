//! T10-A: `DockError::NotInRange`, команды `dock`/`launch`, запреты в `DOCKED`.
use elite_app::{parse, DockError, Game, JumpError};
use elite_core::docking::StationApproach;
use elite_core::flight::Orientation;

fn pose_ok() -> Orientation {
    Orientation {
        nose: [0, 0, -24576],
        roof: [24576, 0, 0],
        side: [-24576, 0, 0],
    }
}

#[test]
fn out_of_range_is_not_no_station() {
    let mut game = Game::new();
    game.set_station_approach(Some(StationApproach {
        position: [0, 0, 200],
        hostile: false,
    }));
    assert_eq!(game.try_dock(&pose_ok(), 8), Err(DockError::NotInRange));
    assert!(!game.docked());
}

#[test]
fn dock_command_uses_try_dock_and_launch_clears_flag() {
    let mut game = Game::new();
    assert_eq!(
        elite_app::execute(&mut game, &parse("dock").unwrap()).text,
        "DOCKED"
    );
    assert!(game.docked());
    assert_eq!(game.jump(1), Err(JumpError::Docked));
    assert_eq!(
        elite_app::execute(&mut game, &parse("fire").unwrap()).text,
        "DOCKED: огонь запрещён."
    );
    assert_eq!(
        elite_app::execute(&mut game, &parse("launch").unwrap()).text,
        "Вылет со станции: свободный полёт."
    );
    assert!(!game.docked());
    assert_eq!(
        elite_app::execute(&mut game, &parse("launch").unwrap()).text,
        "Не пристыкован: вылет невозможен."
    );
}

#[test]
fn second_dock_is_already_docked() {
    let mut game = Game::new();
    assert!(game.try_dock(&pose_ok(), 8).is_ok());
    assert_eq!(game.try_dock(&pose_ok(), 8), Err(DockError::AlreadyDocked));
}
