//! Проверка дампа галактики 0: ровно 256 строк, формат и значения из ядра.
//!
//! Сверка по номерам систем с независимой фикстурой `galaxy0_systems_expected.rs`:
//! система 0 (Tibedied, 2,90), система 1 (четыре твиста дальше) и система 7
//! (Lave, 20,173).

use elite_core::universe::Seeds;
use elite_tools::{dump_galaxy0, dump_line};

#[test]
fn dump_galaxy0_rows_match_the_core() {
    let lines = dump_galaxy0();
    assert_eq!(lines.len(), 256);

    // Якоря по номерам систем: 0, 1 (четыре твиста от системы 0) и 7 (Lave).
    assert_eq!(lines[0], "0 2 90 2 1 8 36 11520");
    assert_eq!(lines[1], "1 152 205 5 7 6 37 16280");
    assert_eq!(lines[7], "7 20 173 5 3 4 25 7000");

    // Каждая строка = поля ядра для своего номера системы.
    for (i, line) in lines.iter().enumerate() {
        let index = i as u8;
        assert_eq!(line, &dump_line(index), "line {index}");
        let seeds = Seeds::system_seeds(index);
        let data = seeds.system_data();
        let expected = format!(
            "{index} {} {} {} {} {} {} {}",
            seeds.galactic_x(),
            seeds.galactic_y(),
            data.economy,
            data.government,
            data.tech_level,
            data.population,
            data.productivity
        );
        assert_eq!(line, &expected, "line {index} fields");
    }
}
