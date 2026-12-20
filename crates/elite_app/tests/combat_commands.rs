use elite_app::{execute, parse, Game};
use elite_core::combat::Enemy;

#[test]
fn fire_missile_ecm_repair_share_execute_path() {
    // Classic stdin and voice TCP both call parse+execute; test that path.
    let mut game = Game::new();
    game.set_enemy(Some(Enemy::hostile_ahead([0, 0, 100])));
    let fired = execute(&mut game, &parse("fire").unwrap());
    assert!(fired.text.contains("Выстрел"), "{fired:?}");
    assert!(execute(&mut game, &parse("missile").unwrap())
        .text
        .contains("Ракета"));
    assert_eq!(game.commander().missiles, 2);
    assert_eq!(
        execute(&mut game, &parse("ecm").unwrap()).text,
        "ECM не установлен."
    );
    assert_eq!(
        execute(&mut game, &parse("repair").unwrap()).text,
        "Ремонт возможен только в DOCKED."
    );
    execute(&mut game, &parse("dock").unwrap());
    assert_eq!(
        execute(&mut game, &parse("repair").unwrap()).text,
        "Ремонт выполнен: энергия, щиты и корпус восстановлены."
    );
}
#[test]
fn voice_phrase_launch_maps_to_command() {
    assert_eq!(elite_app::voice::normalize_phrase("launch"), Some("launch"));
    assert_eq!(elite_app::voice::normalize_phrase("undock"), Some("launch"));
}
