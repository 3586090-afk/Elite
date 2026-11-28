//! Числовые тесты ядра против независимых эталонных фикстур.
//!
//! `galaxy0_expected.rs` — 256 последовательных TT54-твистов (не систем!).
//! `galaxy0_systems_expected.rs` — 256 настоящих систем: по четыре твиста
//! на систему, как в `TT20`/`TT111`.

// Фикстуры — сгенерированные файлы, их типы менять нельзя, поэтому сложность
// типа глушим точечно, только для этих модулей.
#[allow(clippy::type_complexity)]
#[path = "data/galaxy0_expected.rs"]
mod expected;

#[allow(clippy::type_complexity)]
#[path = "data/galaxy0_systems_expected.rs"]
mod systems;

use elite_core::{
    math,
    rng::Rng,
    universe::{Seeds, GALAXY0_SEEDS, LAVE_X, LAVE_Y},
};

use expected::{
    DORND2_EXPECTED, GALAXY0_SYSTEMS as TWIST_SEQUENCE, MUL_EXPECTED, SQRT_EXPECTED, TWIST_EXPECTED,
};

/// 24 итерации DORND от эталонного сида совпадают с фикстурой (A, X, C).
#[test]
fn dornd_matches_reference_sequence() {
    let mut rng = Rng::with_default_seed();
    for (i, &(a, x, carry)) in DORND2_EXPECTED.iter().enumerate() {
        let got = rng.dornd();
        assert_eq!(got.a, a, "iteration {i}: A");
        assert_eq!(got.x, x, "iteration {i}: X");
        assert_eq!(u8::from(got.carry), carry, "iteration {i}: C");
    }
}

/// DORND2 (CLC перед DORND) даёт ровно то же, что DORND: флаг C на входе
/// перезаписывается первой же ROL A.
#[test]
fn dornd2_equals_dornd() {
    let mut plain = Rng::with_default_seed();
    let mut clc = Rng::with_default_seed();
    for i in 0..64 {
        let one = plain.dornd();
        let two = clc.dornd2();
        assert_eq!(one, two, "iteration {i}");
        assert_eq!(
            plain.state(),
            clc.state(),
            "iteration {i}: RAND state must stay identical"
        );
    }
}

/// Нулевое состояние [0,0,0,0] — неподвижная точка: всегда (0, 0) без переноса.
#[test]
fn dornd_zero_state_is_fixed_point() {
    let mut rng = Rng::new([0, 0, 0, 0]);
    for i in 0..16 {
        let got = rng.dornd();
        assert_eq!((got.a, got.x, got.carry), (0, 0, false), "iteration {i}");
        assert_eq!(rng.state(), [0, 0, 0, 0], "iteration {i}: state");
    }
}

/// Один твист сидов совпадает с фикстурой TT54.
#[test]
fn twist_matches_reference() {
    for (i, &(before, after)) in TWIST_EXPECTED.iter().enumerate() {
        let mut seeds = Seeds {
            s0: before[0],
            s1: before[1],
            s2: before[2],
        };
        seeds.twist();
        assert_eq!([seeds.s0, seeds.s1, seeds.s2], after, "case {i}: twist()");

        let by_value = Seeds {
            s0: before[0],
            s1: before[1],
            s2: before[2],
        }
        .twisted();
        assert_eq!(
            [by_value.s0, by_value.s1, by_value.s2],
            after,
            "case {i}: twisted()"
        );
    }
}

/// Все 256 систем галактики 0: сида, координаты и все поля данных.
#[test]
fn galaxy0_all_256_systems() {
    for (i, &(s0, s1, s2, x, y, economy, government, tech_level, population, productivity)) in
        systems::GALAXY0_SYSTEMS.iter().enumerate()
    {
        let seeds = Seeds::system_seeds(i as u8);
        assert_eq!(
            (seeds.s0, seeds.s1, seeds.s2),
            (s0, s1, s2),
            "system {i}: seeds"
        );
        assert_eq!(
            (seeds.galactic_x(), seeds.galactic_y()),
            (x, y),
            "system {i}: galactic coordinates"
        );
        let data = seeds.system_data();
        assert_eq!(
            (
                data.economy,
                data.government,
                data.tech_level,
                data.population,
                data.productivity
            ),
            (economy, government, tech_level, population, productivity),
            "system {i}: system data"
        );
    }
}

/// Старая фикстура — 256 последовательных TT54-твистов, а не систем.
/// Проверяем именно это, чтобы никто снова не перепутал индексации.
#[test]
fn legacy_fixture_is_twist_sequence() {
    for (i, &(s0, s1, s2, _, _, _, _, _, _, _)) in TWIST_SEQUENCE.iter().enumerate() {
        let seeds = GALAXY0_SEEDS.twisted_times(i as u32);
        assert_eq!(
            (seeds.s0, seeds.s1, seeds.s2),
            (s0, s1, s2),
            "twist step {i}"
        );
    }
}

/// Якорь Lave: классические опубликованные данные системы.
#[test]
fn lave_anchor() {
    // Lave — System 7, Galaxy 0; 7 * 4 = 28 твистов от стартовых сидов.
    let lave = Seeds::system_seeds(7);
    assert_eq!(
        GALAXY0_SEEDS.twisted_times(28),
        lave,
        "Lave seeds by 28 twists"
    );
    assert_eq!(
        (lave.s0, lave.s1, lave.s2),
        (0xAD38, 0x149C, 0x151D),
        "Lave seeds"
    );
    assert_eq!(
        (lave.galactic_x(), lave.galactic_y()),
        (LAVE_X, LAVE_Y),
        "Lave coordinates"
    );

    let data = lave.system_data();
    assert_eq!(
        (data.economy, data.government),
        (5, 3),
        "Lave economy/government"
    );
    assert_eq!(data.tech_level, 4, "Lave tech level (5 on screen)");
    assert_eq!(data.tech_level + 1, 5, "Lave tech level as shown");
    assert_eq!(data.population, 25, "Lave population = 2.5 billion");
    assert_eq!(data.productivity, 7000, "Lave productivity");
    assert_eq!(systems::LAVE_SYSTEM_INDEX, 7);
}

/// Инварианты по всем 256 системам и уникальность галактических координат.
#[test]
fn system_invariants() {
    let mut coords = std::collections::HashSet::new();
    for (i, &(_, _, _, x, y, _, _, _, population, _)) in systems::GALAXY0_SYSTEMS.iter().enumerate()
    {
        let seeds = Seeds::system_seeds(i as u8);
        let data = seeds.system_data();
        assert!((1..=71).contains(&population), "system {i}: population");
        assert!(data.tech_level <= 14, "system {i}: tech level");
        assert!(data.economy <= 7, "system {i}: economy");
        assert!(data.government <= 7, "system {i}: government");
        assert!(
            coords.insert((x, y)),
            "duplicate coordinates ({x}, {y}) at system {i}"
        );
        assert_eq!(
            (seeds.galactic_x(), seeds.galactic_y()),
            (x, y),
            "system {i}: coordinates"
        );
    }
}

/// SQRT(R Q) совпадает с фикстурой LL5.
#[test]
fn sqrt_matches_reference() {
    for (i, &(r, q, s)) in SQRT_EXPECTED.iter().enumerate() {
        assert_eq!(math::sqrt_ll5(r, q), s, "case {i}: SQRT({r:02X} {q:02X})");
    }
}

/// Свойство целого корня: s*s <= n < (s+1)^2, и монотонность на всём 16-битном диапазоне.
#[test]
fn sqrt_monotone_precision() {
    for &(r, q, s) in SQRT_EXPECTED.iter() {
        let n = u32::from(r) * 256 + u32::from(q);
        let root = u32::from(s);
        assert!(root * root <= n, "SQRT({r:02X} {q:02X}): {root}^2 > {n}");
        let next = root + 1;
        assert!(n < next * next, "SQRT({r:02X} {q:02X}): {n} >= {next}^2");
    }

    let mut prev = 0u32;
    for n in 0..=0xFFFF_u32 {
        let cur = u32::from(math::sqrt_ll5((n >> 8) as u8, n as u8));
        assert!(cur >= prev, "sqrt decreased at {n}: {prev} -> {cur}");
        let cur64 = u64::from(cur);
        assert!(cur64 * cur64 <= u64::from(n), "sqrt too big at {n}");
        let nxt64 = cur64 + 1;
        assert!(u64::from(n) < nxt64 * nxt64, "sqrt too small at {n}");
        prev = cur;
    }
}

/// MULTU/SQUA2 совпадают с фикстурой; при p == q результат MULTU равен SQUA2.
#[test]
fn mul_matches_reference() {
    for (i, &(p, q, hi, lo)) in MUL_EXPECTED.iter().enumerate() {
        assert_eq!(math::multu(p, q), (hi, lo), "case {i}: MULTU({p} * {q})");
        if p == q {
            assert_eq!(math::squa2(p), (hi, lo), "case {i}: SQUA2({p})");
            assert_eq!(math::squa2(q), (hi, lo), "case {i}: SQUA2({q})");
        }
    }
}

/// Нумерация систем: один шаг = четыре твиста (`tt20.asm:17-28`).
#[test]
fn galaxy0_system_numbers_are_four_twists() {
    for i in 0..=255u8 {
        let number = u32::from(i);
        let seeds = Seeds::system_seeds(i);
        assert_eq!(
            seeds,
            GALAXY0_SEEDS.twisted_times(number * 4),
            "system {i}: four twists per system"
        );
    }
}
