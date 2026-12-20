use elite_app::{execute, parse, sound, Game};

#[test]
fn instruments_show_combat_state() {
    let game = Game::new();
    let text = game.instruments_text();
    assert!(text.contains("энергия 255"), "{text}");
    assert!(text.contains("противник: нет"), "{text}");
}

#[test]
fn instruments_command_via_shared_execute() {
    let mut game = Game::new();
    assert!(execute(&mut game, &parse("instruments").unwrap())
        .text
        .contains("Приборы"));
}

#[test]
fn wav_header_and_length_are_valid() {
    let bytes = sound::wav_bytes(sound::SoundEvent::Laser);
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..12], b"WAVE");
    assert_eq!(bytes.len(), 44 + 960); // 880 Hz, 120 ms @ 8000 Hz
}
