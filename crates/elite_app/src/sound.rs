//! T11: own sound substitutes — no reference assets.
//! Integer-only square-wave WAV (8-bit PCM, 8000 Hz). Events are
//! generated, never loaded; both control paths (stdin/voice) share
//! `commands::execute`, so a sound event follows the same outcome.

/// Sound event (own substitute, not from the reference).
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum SoundEvent {
    Laser,
    Missile,
    Hit,
    Docked,
    Jump,
    Ecm,
    Alarm,
}

/// (frequency Hz, duration ms) for each event.
#[must_use]
pub fn tone(event: SoundEvent) -> (u32, u32) {
    match event {
        SoundEvent::Laser => (880, 120),
        SoundEvent::Missile => (220, 200),
        SoundEvent::Hit => (110, 150),
        SoundEvent::Docked => (440, 200),
        SoundEvent::Jump => (660, 300),
        SoundEvent::Ecm => (1320, 100),
        SoundEvent::Alarm => (330, 250),
    }
}

/// Build a complete WAV file (8-bit PCM, mono, 8000 Hz) for `event`.
#[must_use]
pub fn wav_bytes(event: SoundEvent) -> Vec<u8> {
    let (freq, ms) = tone(event);
    let samples: u32 = 8000 * ms / 1000;
    let mut out = Vec::with_capacity(44 + samples as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + samples).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&8000u32.to_le_bytes());
    out.extend_from_slice(&8000u32.to_le_bytes()); // byte rate
    out.extend_from_slice(&1u16.to_le_bytes()); // block align
    out.extend_from_slice(&8u16.to_le_bytes()); // bits
    out.extend_from_slice(b"data");
    out.extend_from_slice(&samples.to_le_bytes());
    let period = 8000 / freq.max(1);
    for i in 0..samples {
        out.push(if i % period < period / 2 { 200 } else { 55 });
    }
    out
}

/// File name for an event, e.g. `laser.wav`.
#[must_use]
pub fn file_name(event: SoundEvent) -> &'static str {
    match event {
        SoundEvent::Laser => "laser.wav",
        SoundEvent::Missile => "missile.wav",
        SoundEvent::Hit => "hit.wav",
        SoundEvent::Docked => "docked.wav",
        SoundEvent::Jump => "jump.wav",
        SoundEvent::Ecm => "ecm.wav",
        SoundEvent::Alarm => "alarm.wav",
    }
}
