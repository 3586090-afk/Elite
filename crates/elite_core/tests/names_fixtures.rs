//! Проверки имён систем (`cpl` + `QQ16`) и galactic hyperdrive (`Ghy`).
//!
//! Фикстура `data/names_expected.rs` получена НЕ кодом Rust, а отдельной
//! Python-моделью 6502-инструкций (`docs/tasks/T05_gen_names.py`), которая
//! шаг за шагом повторяет `cpl.asm:17-98`, `tt54.asm:35-67`, `qq16.asm:22-55`,
//! `tt20.asm:17-28` и `ghy.asm:191-239` побайтово, с флагом переноса C.

#[path = "data/names_expected.rs"]
mod expected;

use elite_core::universe::{
    galaxy_seeds_after_jumps, next_galaxy_count, rotate_galaxy_seeds, system_name, Seeds,
    GALACTIC_HYPERSPACE_ARRIVE, GALAXY0_SEEDS, GALAXY_COUNT_CYCLE, LAVE_X, LAVE_Y,
    NAME_TOKEN_COUNT, QQ16_TOKENS,
};

/// Имя системы 7 галактики 0 = Lave (`na_per_cent`: координаты 20,173; `rupla.asm`: System 7).
#[test]
fn lave_system_seven_name_is_lave() {
    let lave = Seeds::system_seeds(7);
    assert_eq!(lave.galactic_x(), LAVE_X, "Lave X");
    assert_eq!(lave.galactic_y(), LAVE_Y, "Lave Y");
    assert_eq!(system_name(&lave), "LAVE");
    assert_eq!(expected::NAMES_GALAXY0[7], "LAVE", "fixture: system 7");
}

/// Имя системы 0 галактики 0 = Tibedied (сида `QQ21`/`QQ15` = &5A4A, &0248, &B753).
#[test]
fn tibedied_system_zero_name_is_tibedied() {
    let tibedied = Seeds::system_seeds(0);
    assert_eq!(tibedied, GALAXY0_SEEDS, "system 0 = стартовые сида");
    assert_eq!(system_name(&tibedied), "TIBEDIED");
    assert_eq!(expected::NAMES_GALAXY0[0], "TIBEDIED", "fixture: system 0");
}

/// Все 256 имён галактики 0 против независимой Python-модели.
#[test]
fn all_256_system_names_match_python_model() {
    assert_eq!(expected::NAMES_GALAXY0.len(), 256);
    for index in 0..=255u8 {
        let seeds = Seeds::system_seeds(index);
        assert_eq!(
            system_name(&seeds),
            expected::NAMES_GALAXY0[usize::from(index)],
            "system {index}"
        );
    }
}

/// Точечные имена зашиты в тест литералами (16 систем), независимо от фикстуры.
#[test]
fn spot_names_match_hardcoded_literals() {
    let expected_names: [(u8, &str); 16] = [
        (0, "TIBEDIED"),
        (1, "QUBE"),
        (2, "LELEER"),
        (3, "BIARGE"),
        (4, "XEQUERIN"),
        (5, "TIRAOR"),
        (6, "RABEDIRA"),
        (7, "LAVE"),
        (8, "ZAATXE"),
        (9, "DIUSREZA"),
        (10, "TEA?ATIS"),
        (11, "RIINUS"),
        (12, "ESBIZA"),
        (13, "ONTIMAXE"),
        (14, "CEBETELA"),
        (15, "CEEDRA"),
    ];
    for (index, name) in expected_names {
        assert_eq!(
            system_name(&Seeds::system_seeds(index)),
            name,
            "system {index}"
        );
    }
}

/// Имена из комментариев эталона: `tt23.asm:208` и `tt23.asm:516` называют
/// системы рядом с Lave в галактике 0 — Qutiri, Orrere, Tionisla.
#[test]
fn atlas_names_from_reference_comments() {
    assert_eq!(
        system_name(&Seeds::system_seeds(124)),
        "TIONISLA",
        "tt23.asm:516"
    );
    assert_eq!(
        system_name(&Seeds::system_seeds(193)),
        "ORRERE",
        "tt23.asm:516"
    );
    assert_eq!(
        system_name(&Seeds::system_seeds(227)),
        "QUTIRI",
        "tt23.asm:208"
    );
}

/// `cpl.asm:19-31` и `cpl.asm:82-95` (TT53/TT56): сида вызываются не мутируются.
#[test]
fn system_name_does_not_mutate_seeds() {
    for index in [0u8, 1, 4, 7, 10, 42, 124, 255] {
        let seeds = Seeds::system_seeds(index);
        let before = seeds;
        let name = system_name(&seeds);
        assert_eq!(seeds, before, "system {index}: cpl backup/restore QQ15");
        assert_eq!(
            seeds, before,
            "system {index}: повторный вызов не меняет сида"
        );
        assert!(!name.is_empty(), "system {index}: пустое имя");
    }
}

/// Форма имени: чётная длина ≤ 8, каждый фрагмент — токен `QQ16`,
/// длина зависит от бита 6 `s0_lo` (`cpl.asm:32-44`).
#[test]
fn name_shape_and_token_rules() {
    let mut four_token_systems = 0usize;
    for index in 0..=255u8 {
        let seeds = Seeds::system_seeds(index);
        let name = system_name(&seeds);
        let chars: Vec<char> = name.chars().collect();

        assert_eq!(chars.len() % 2, 0, "system {index}: нечётная длина {name}");
        assert!(
            chars.len() <= 8,
            "system {index}: длина {} > 8",
            chars.len()
        );

        for chunk in chars.chunks(2) {
            let pair: String = chunk.iter().collect();
            assert!(
                QQ16_TOKENS[..].contains(&pair.as_str()),
                "system {index}: фрагмент {pair} не в QQ16"
            );
        }

        if seeds.s0 as u8 & 0x40 != 0 {
            four_token_systems += 1;
            // 4 токена, из них максимум один ноль: длина 6 или 8.
            assert!(
                chars.len() == 6 || chars.len() == 8,
                "system {index}: 4 токена, длина {}",
                chars.len()
            );
        } else {
            // 3 токена, из них максимум два нуля: длина 2, 4 или 6.
            assert!(
                chars.len() == 2 || chars.len() == 4 || chars.len() == 6,
                "system {index}: 3 токена, длина {}",
                chars.len()
            );
        }
    }
    // Независимая модель: у 96 из 256 систем галактики 0 бит 6 s0_lo установлен.
    assert_eq!(four_token_systems, 96, "систем с 4 токенами");
}

/// Таблица `QQ16` (`qq16.asm:24-55`) — токены 128..159 ровно в этом порядке.
#[test]
fn qq16_token_table_matches_reference() {
    assert_eq!(NAME_TOKEN_COUNT, 32);
    assert_eq!(QQ16_TOKENS.len(), 32);
    // `qq16.asm:24-55`: 32 токена 128..159, индекс = token - 128.
    let reference: [&str; 32] = [
        "AL", "LE", "XE", "GE", "ZA", "CE", "BI", "SO", "US", "ES", "AR", "MA", "IN", "DI", "RE",
        "A?", "ER", "AT", "EN", "BE", "RA", "LA", "VE", "TI", "ED", "OR", "QU", "AN", "TE", "IS",
        "RI", "ON",
    ];
    assert_eq!(&QQ16_TOKENS[..], &reference, "qq16.asm:24-55");
    // Токен 128 (`AL`) в именах не печатается: `cpl.asm:58-59` пропускает
    // значение 0 из `s2_hi & %11111` ещё до `ORA #%10000000` (`cpl.asm:61-68`).
    assert_eq!(QQ16_TOKENS[0], "AL");
    assert_eq!(QQ16_TOKENS[1], "LE", "токен 129");
    assert_eq!(QQ16_TOKENS[31], "ON", "токен 159");
    assert_eq!(QQ16_TOKENS[21], "LA", "token 149");
    assert_eq!(QQ16_TOKENS[22], "VE", "token 150");
    assert_eq!(QQ16_TOKENS[23], "TI", "token 151");
    assert_eq!(QQ16_TOKENS[19], "BE", "token 147");
    assert_eq!(QQ16_TOKENS[13], "DI", "token 141");
    assert_eq!(QQ16_TOKENS[24], "ED", "token 152");
}

/// `ghy.asm:227-239`: прыжок = ROL каждого из 6 байтов `QQ21` на 1 бит влево.
#[test]
fn galactic_jump_is_rol_of_each_seed_byte() {
    for jump in 0..8usize {
        let current = Seeds::from_bytes(expected::GALAXY_SEEDS_BY_JUMPS[jump]);
        let next = Seeds::from_bytes(expected::GALAXY_SEEDS_BY_JUMPS[(jump + 1) % 8]);
        assert_eq!(rotate_galaxy_seeds(current), next, "jump from {jump}");

        for (i, byte) in current.to_bytes().iter().enumerate() {
            // 6502 `ROL` = циклический сдвиг влево внутри байта (`ghy.asm:227-239`);
            // lints требуют `rotate_left`, семантика та же: 01234567 -> 12345670.
            let rol = byte.rotate_left(1);
            assert_eq!(
                next.to_bytes()[i],
                rol,
                "jump {jump}, byte {i}: ROL {byte:08b} -> {rol:08b}"
            );
        }
    }
}

/// 8 galactic jumps возвращают исходные сида (`qq21.asm:9-12`).
#[test]
fn eight_galactic_jumps_return_to_original_seeds() {
    let mut seeds = GALAXY0_SEEDS;
    for jump in 1..8 {
        seeds = rotate_galaxy_seeds(seeds);
        assert_ne!(seeds, GALAXY0_SEEDS, "прыжок {jump} из 8 уже вернул сида");
    }
    seeds = rotate_galaxy_seeds(seeds);
    assert_eq!(seeds, GALAXY0_SEEDS, "8 прыжков = цикл");

    assert_eq!(galaxy_seeds_after_jumps(0), GALAXY0_SEEDS);
    assert_eq!(galaxy_seeds_after_jumps(8), GALAXY0_SEEDS);
    assert_eq!(galaxy_seeds_after_jumps(16), GALAXY0_SEEDS);
    assert_eq!(
        galaxy_seeds_after_jumps(9),
        galaxy_seeds_after_jumps(1),
        "счётчик цикличен по 8"
    );
}

/// Сида после 0..7 прыжков против фикстуры, один прыжок = `rotate_galaxy_seeds`.
#[test]
fn galaxy_seeds_after_jumps_match_fixture() {
    for jump in 0..8u8 {
        assert_eq!(
            galaxy_seeds_after_jumps(jump),
            Seeds::from_bytes(expected::GALAXY_SEEDS_BY_JUMPS[usize::from(jump)]),
            "galaxy seeds after {jump} jumps"
        );
    }
    assert_eq!(
        galaxy_seeds_after_jumps(1),
        rotate_galaxy_seeds(GALAXY0_SEEDS)
    );
    assert_eq!(GALAXY_COUNT_CYCLE, 8);
}

/// `ghy.asm:204-210`: `INC GCNT` + `AND #7`, то есть галактики 0..7 по циклу.
#[test]
fn galaxy_count_cycles_zero_to_seven() {
    let mut gcnt = 0u8;
    for step in 0..8 {
        let next = next_galaxy_count(gcnt);
        assert_eq!(next, expected::GALAXY_COUNT_AFTER_JUMP[usize::from(gcnt)]);
        assert!(next < 8, "GCNT {next} вне 0..7");
        assert_eq!(next, (step + 1) % 8, "порядок галактик");
        gcnt = next;
    }
    assert_eq!(gcnt, 0, "8 прыжков -> галактика 0");
    assert_eq!(expected::GALAXY_ARRIVE_X, GALACTIC_HYPERSPACE_ARRIVE.0);
    assert_eq!(expected::GALAXY_ARRIVE_Y, GALACTIC_HYPERSPACE_ARRIVE.1);
    assert_eq!(GALACTIC_HYPERSPACE_ARRIVE, (96, 96), "ghy.asm:270-276");
}

/// T01-семантика не пострадала: `system_seeds` = 4 твиста на номер системы,
/// байтовый порядок `QQ15` little-endian.
#[test]
fn seeds_semantics_and_byte_order_unchanged() {
    assert_eq!(Seeds::system_seeds(0), GALAXY0_SEEDS);
    assert_eq!(
        Seeds::system_seeds(1),
        GALAXY0_SEEDS.twisted_times(4),
        "TT20 = 4 твиста"
    );
    assert_eq!(Seeds::system_seeds(7), GALAXY0_SEEDS.twisted_times(28));

    assert_eq!(
        GALAXY0_SEEDS.to_bytes(),
        [0x4A, 0x5A, 0x48, 0x02, 0x53, 0xB7]
    );
    for index in 0..=255u8 {
        let seeds = Seeds::system_seeds(index);
        assert_eq!(
            Seeds::from_bytes(seeds.to_bytes()),
            seeds,
            "system {index}: round-trip"
        );
        assert_eq!(
            seeds.galactic_x(),
            seeds.to_bytes()[3],
            "system {index}: X = s1_hi"
        );
        assert_eq!(
            seeds.galactic_y(),
            seeds.to_bytes()[1],
            "system {index}: Y = s0_hi"
        );
    }
}
