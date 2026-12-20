use elite_core::combat::{ai_action, AiAction, CombatState, Enemy, FireError, HitOutcome};
use elite_core::commander::{LASER_BEAM, LASER_PULSE};

#[test]
fn fire_spends_energy_and_returns_damage() {
    let mut s = CombatState::new_full();
    assert_eq!(
        s.fire(LASER_PULSE),
        Ok(elite_core::combat::FireOutcome {
            damage: 15,
            energy_after: 240
        })
    );
    let mut weak = CombatState {
        energy: 10,
        shield: 0,
        hull: 100,
        ecm_ticks: 0,
    };
    assert_eq!(
        weak.fire(LASER_BEAM),
        Err(FireError::NoEnergy {
            energy: 10,
            needed: 143
        })
    );
}
#[test]
fn shield_absorbs_then_hull_takes_overflow() {
    let mut s = CombatState {
        energy: 255,
        shield: 10,
        hull: 50,
        ecm_ticks: 0,
    };
    assert_eq!(
        s.apply_hit(10),
        HitOutcome::ShieldAbsorbed { shield_after: 0 }
    );
    assert_eq!(s.apply_hit(20), HitOutcome::HullDamaged { hull_after: 30 });
}
#[test]
fn ecm_halves_missile_damage() {
    let mut s = CombatState {
        energy: 255,
        shield: 0,
        hull: 100,
        ecm_ticks: 0,
    };
    s.activate_ecm().unwrap();
    assert_eq!(
        s.missile_hit(100),
        HitOutcome::HullDamaged { hull_after: 50 }
    );
}
#[test]
fn ai_fires_when_aimed_and_in_range() {
    let enemy = Enemy::hostile_ahead([0, 0, 100]);
    assert_eq!(
        ai_action(&enemy, [0, 0, 0]),
        AiAction::Fire {
            damage: LASER_PULSE
        }
    );
}
