//! T10-A: combat core — energy, shields, hull, lasers, missiles, ECM, AI.
//!
//! Integer-only, deterministic, no I/O. Both control paths (classic stdin
//! and voice TCP) reach combat only through `elite_app::commands::execute`,
//! which calls the `Game` wrappers below — the voice path never bypasses it.
//! Laser power/cost reuse the `LASER_*` byte values from `commander.rs`:
//! pulse = 15, beam = 143. All combat quantities are bytes (0..=255).

use crate::commander::{LASER_NONE, LASER_PULSE};
use crate::flight::Orientation;

/// Maximum energy (byte).
pub const MAX_ENERGY: u8 = 255;
/// Maximum shield (byte).
pub const MAX_SHIELD: u8 = 255;
/// Maximum hull (byte).
pub const MAX_HULL: u8 = 255;
/// Energy spent by ECM activation.
pub const ECM_COST: u8 = 10;
/// Ticks ECM stays active after activation.
pub const ECM_DURATION: u8 = 10;
/// Missile damage (byte).
pub const MISSILE_DAMAGE: u8 = 100;
/// Laser firing range in fine units (T07 scale).
pub const FIRE_RANGE: i32 = 2000;
/// Energy recharge per tick.
pub const ENERGY_RECHARGE: u8 = 2;
/// Shield recharge per tick (only while hull is intact).
pub const SHIELD_RECHARGE: u8 = 1;

/// Outcome of a hit: shield absorbs first, hull second.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum HitOutcome {
    ShieldAbsorbed { shield_after: u8 },
    HullDamaged { hull_after: u8 },
    Destroyed,
}

/// Why a laser shot was refused.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum FireError {
    NoLaser,
    NoEnergy { energy: u8, needed: u8 },
    Destroyed,
}

/// Result of a successful shot (hit application is the caller's job).
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct FireOutcome {
    pub damage: u8,
    pub energy_after: u8,
}

/// ECM activation refusal.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum EcmError {
    NoEquipment,
    NoEnergy { energy: u8, needed: u8 },
    Destroyed,
}

/// Combat state of one ship.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct CombatState {
    pub energy: u8,
    pub shield: u8,
    pub hull: u8,
    pub ecm_ticks: u8,
}

impl CombatState {
    /// Full energy, full shields, full hull, ECM off.
    #[must_use]
    pub fn new_full() -> Self {
        Self {
            energy: MAX_ENERGY,
            shield: MAX_SHIELD,
            hull: MAX_HULL,
            ecm_ticks: 0,
        }
    }

    #[must_use]
    pub fn is_destroyed(&self) -> bool {
        self.hull == 0
    }

    /// Spend `laser_power` energy; damage equals power. `LASER_NONE` is refused.
    pub fn fire(&mut self, laser_power: u8) -> Result<FireOutcome, FireError> {
        if self.is_destroyed() {
            return Err(FireError::Destroyed);
        }
        if laser_power == LASER_NONE {
            return Err(FireError::NoLaser);
        }
        if self.energy < laser_power {
            return Err(FireError::NoEnergy {
                energy: self.energy,
                needed: laser_power,
            });
        }
        self.energy -= laser_power;
        Ok(FireOutcome {
            damage: laser_power,
            energy_after: self.energy,
        })
    }

    /// Apply damage: shields absorb first, overflow hits the hull.
    pub fn apply_hit(&mut self, damage: u8) -> HitOutcome {
        if self.is_destroyed() {
            return HitOutcome::Destroyed;
        }
        let remaining = damage.saturating_sub(self.shield);
        self.shield = self.shield.saturating_sub(damage);
        if remaining == 0 {
            return HitOutcome::ShieldAbsorbed {
                shield_after: self.shield,
            };
        }
        self.hull = self.hull.saturating_sub(remaining);
        if self.hull == 0 {
            HitOutcome::Destroyed
        } else {
            HitOutcome::HullDamaged {
                hull_after: self.hull,
            }
        }
    }

    /// Missile hit: ECM halves the damage (integer division).
    pub fn missile_hit(&mut self, damage: u8) -> HitOutcome {
        let effective = if self.ecm_ticks > 0 {
            damage / 2
        } else {
            damage
        };
        self.apply_hit(effective)
    }

    /// Activate ECM (requires the caller to have checked the equipment bit).
    pub fn activate_ecm(&mut self) -> Result<(), EcmError> {
        if self.is_destroyed() {
            return Err(EcmError::Destroyed);
        }
        if self.energy < ECM_COST {
            return Err(EcmError::NoEnergy {
                energy: self.energy,
                needed: ECM_COST,
            });
        }
        self.energy -= ECM_COST;
        self.ecm_ticks = ECM_DURATION;
        Ok(())
    }

    /// One tick: recharge energy/shields, count ECM down.
    pub fn tick(&mut self) {
        if self.is_destroyed() {
            return;
        }
        self.energy = self.energy.saturating_add(ENERGY_RECHARGE);
        self.shield = self.shield.saturating_add(SHIELD_RECHARGE);
        self.ecm_ticks = self.ecm_ticks.saturating_sub(1);
    }

    /// Full repair (docked only — enforced by the caller).
    pub fn repair(&mut self) {
        *self = Self::new_full();
    }
}

/// Enemy ship: position, orientation and its own combat state.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Enemy {
    pub position: [i32; 3],
    pub orientation: Orientation,
    pub combat: CombatState,
    pub hostile: bool,
    pub speed: u8,
}

impl Enemy {
    /// Hostile Viper-like enemy ahead of the player, full combat state.
    #[must_use]
    pub fn hostile_ahead(position: [i32; 3]) -> Self {
        Self {
            position,
            orientation: Orientation::front(),
            combat: CombatState::new_full(),
            hostile: true,
            speed: 16,
        }
    }
}

/// What the deterministic AI decides this tick.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum AiAction {
    Hold,
    Pursue,
    TurnToward,
    Fire { damage: u8 },
    Destroyed,
}

/// Deterministic AI: aim first (nose dot target > 0), then fire in range
/// when energy allows; otherwise pursue. Friendly ships hold.
#[must_use]
pub fn ai_action(enemy: &Enemy, player_position: [i32; 3]) -> AiAction {
    if enemy.combat.is_destroyed() {
        return AiAction::Destroyed;
    }
    if !enemy.hostile {
        return AiAction::Hold;
    }
    let delta = [
        player_position[0] - enemy.position[0],
        player_position[1] - enemy.position[1],
        player_position[2] - enemy.position[2],
    ];
    let dot: i64 = enemy
        .orientation
        .nose
        .iter()
        .zip(delta.iter())
        .map(|(n, d)| *n as i64 * *d as i64)
        .sum();
    if dot <= 0 {
        return AiAction::TurnToward;
    }
    let dist_sq: i64 = delta.iter().map(|d| *d as i64 * *d as i64).sum();
    if dist_sq <= i64::from(FIRE_RANGE) * i64::from(FIRE_RANGE)
        && enemy.combat.energy >= LASER_PULSE
    {
        return AiAction::Fire {
            damage: LASER_PULSE,
        };
    }
    AiAction::Pursue
}
