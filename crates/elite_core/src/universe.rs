//! Генерация систем галактики Elite: сиды, твисты, данные системы.
//!
//! Источники (эталонный репозиторий, только чтение):
//! * `library/common/main/subroutine/tt54.asm:35-67` — один твист сидов;
//! * `library/common/main/subroutine/tt20.asm:17-28` — четыре твиста = следующий номер системы;
//! * `library/common/main/subroutine/tt24.asm:28-124` — экономика, правительство, tech level, население, производительность;
//! * `library/common/main/subroutine/tt23.asm:524-528` и `library/common/main/subroutine/tt111.asm:93-96` — галактические координаты;
//! * `library/common/main/variable/na_per_cent-na2_per_cent.asm:118-123` — Lave и стартовые сиды галактики 0;
//! * `library/common/main/subroutine/cpl.asm:17-98` и `variable/qq16.asm:22-55` — имя системы из сидов;
//! * `library/common/main/subroutine/ghy.asm:191-239` и `variable/qq21.asm` — galactic hyperdrive.

/// Стартовые сиды галактики 0: `QQ15`, `QQ15+2`, `QQ15+4` (`TT81`).
pub const GALAXY0_SEEDS: Seeds = Seeds {
    s0: 0x5A4A,
    s1: 0x0248,
    s2: 0xB753,
};

/// Галактическая координата X системы Lave (`library/common/main/variable/na_per_cent-na2_per_cent.asm:118`).
pub const LAVE_X: u8 = 20;

/// Галактическая координата Y системы Lave (`library/common/main/variable/na_per_cent-na2_per_cent.asm:119`).
pub const LAVE_Y: u8 = 173;

/// Три 16-битных сида системы (`QQ15`, `QQ15+2`, `QQ15+4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Seeds {
    /// s0 — старший байт задаёт экономику и Y, младший участвует в твистах.
    pub s0: u16,
    /// s1 — содержит правительство (биты 3-5 младшего байта) и X.
    pub s1: u16,
    /// s2 — третий сид твист-последовательности.
    pub s2: u16,
}

/// Данные системы, полученные из сидов (`TT24`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemData {
    /// Экономика, 0..7.
    pub economy: u8,
    /// Правительство, 0..7.
    pub government: u8,
    /// Tech level, 0..14; на экране показывается `tech_level + 1`.
    pub tech_level: u8,
    /// Население, 1..71, в единицах 0.1 млрд.
    pub population: u8,
    /// Производительность, 96..62480.
    pub productivity: u16,
}

impl Seeds {
    /// Один твист сидов (`tt54.asm:35-67`):
    ///
    /// ```text
    /// tmp = s0 + s1
    /// s0 = s1
    /// s1 = s2
    /// s2 = tmp + s1
    /// ```
    ///
    /// `tmp` считается ДО перезаписи `s0` и `s1`; в эталоне это 16-битные
    /// `CLC`/`ADC` пары байтов, то есть сложение по модулю 65536.
    pub fn twist(&mut self) {
        let tmp = self.s0.wrapping_add(self.s1);
        self.s0 = self.s1;
        self.s1 = self.s2;
        self.s2 = tmp.wrapping_add(self.s1);
    }

    /// То же, что [`Seeds::twist`], но возвращает копию.
    #[must_use]
    pub fn twisted(mut self) -> Seeds {
        self.twist();
        self
    }

    /// Галактическая координата X: старший байт `s1`
    /// (`tt23.asm:524-528`, `tt111.asm:93-96`).
    #[must_use]
    pub fn galactic_x(&self) -> u8 {
        (self.s1 >> 8) as u8
    }

    /// Галактическая координата Y: старший байт `s0`
    /// (`tt23.asm:524-528`, `tt111.asm:93-96`).
    #[must_use]
    pub fn galactic_y(&self) -> u8 {
        (self.s0 >> 8) as u8
    }

    /// Данные системы по сидам (`tt24.asm:28-124`).
    #[must_use]
    pub fn system_data(&self) -> SystemData {
        let s0_hi = (self.s0 >> 8) & 0xFF;
        let s1_hi = (self.s1 >> 8) & 0xFF;
        let s1_lo = self.s1 & 0xFF;

        // Экономика — биты 0-2 из s0_hi, правительство — биты 3-5 из s1_lo.
        let mut economy = s0_hi & 7;
        let government = (s1_lo >> 3) & 7;

        // Анархия (0) и феодаллизм (1) не могут быть богатые: взводим бит 1 экономики.
        if government <= 1 {
            economy |= 2;
        }

        let flipped_economy = economy ^ 7;

        // Tech level = flipped_economy + (s1_hi AND %11) + government / 2,
        // где government / 2 сделан как LSR с последующим ADC, то есть округление вверх.
        let tech_level =
            (flipped_economy + (s1_hi & 3) + (government >> 1) + (government & 1)) & 0xFF;

        // Население: (tech level * 4) + economy + government + 1.
        // tech level * 4 — это два ASL A, младший байт переполняется по-8-битно.
        let population = (tech_level * 4 + economy + government + 1) & 0xFF;

        // Производительность: (flipped_economy + 3) * (government + 4) * population * 8.
        // Первые два множителя перемножаются MULTU (младший байт результата),
        // затем MULTU с population даёт 16-битное (A P), и три пары ASL P / ROL A
        // умножают эту пару на 8, поэтому итог усечён до 16 бит: u16 здесь — это
        // ровно пара (A P), она сама и есть взятие остатка по 65536.
        let productivity = ((flipped_economy + 3) * (government + 4)) * population * 8;

        SystemData {
            economy: economy as u8,
            government: government as u8,
            tech_level: tech_level as u8,
            population: population as u8,
            productivity,
        }
    }

    /// Сида системы с игровым номером `index` в галактике 0.
    ///
    /// Один шаг нумерации систем — четыре твиста сидов (`tt20.asm:17-28`),
    /// поэтому система `index` сидит на твисте `4 * index`. Система 0 —
    /// стартовые сида (`TT81`). Lave — `System 7, Galaxy 0`
    /// (`library/enhanced/main/variable/rupla.asm:70`), то есть твист 28.
    #[must_use]
    pub fn system_seeds(index: u8) -> Seeds {
        GALAXY0_SEEDS.twisted_times(u32::from(index) * 4)
    }

    /// Сида по числу твистов от стартовых сидов галактики 0. Нужен для
    /// сверки с фикстурой `galaxy0_expected.rs`, которая индексирована
    /// твистами, а не номерами систем.
    #[must_use]
    pub fn twisted_times(&self, times: u32) -> Seeds {
        let mut seeds = *self;
        for _ in 0..times {
            seeds.twist();
        }
        seeds
    }

    /// Сида в том же порядке байтов, что в памяти 6502 (`QQ15`/`QQ21`, little-endian
    /// пары `EQUW`): `[s0_lo, s0_hi, s1_lo, s1_hi, s2_lo, s2_hi]`.
    ///
    /// Именно в этом порядке `cpl.asm` читает `QQ15+5` (s2_hi) и `BIT QQ15` (s0_lo),
    /// а `ghy.asm:229-233` делает `ROL QQ21,X` по байтам 5..0.
    #[must_use]
    pub fn to_bytes(&self) -> [u8; 6] {
        [
            self.s0 as u8,
            (self.s0 >> 8) as u8,
            self.s1 as u8,
            (self.s1 >> 8) as u8,
            self.s2 as u8,
            (self.s2 >> 8) as u8,
        ]
    }

    /// Обратная операция к [`Seeds::to_bytes`] — собрать сида из 6 байтов памяти.
    #[must_use]
    pub fn from_bytes(bytes: [u8; 6]) -> Seeds {
        Seeds {
            s0: u16::from(bytes[1]) << 8 | u16::from(bytes[0]),
            s1: u16::from(bytes[3]) << 8 | u16::from(bytes[2]),
            s2: u16::from(bytes[5]) << 8 | u16::from(bytes[4]),
        }
    }
}

/// Количество двухбуквенных токенов `QQ16`: токены 128..159 (`qq16.asm:24-55`).
pub const NAME_TOKEN_COUNT: usize = 32;

/// Маска токена имени: `AND #%00011111` из `cpl.asm:56`.
pub const NAME_TOKEN_MASK: u8 = 0x1F;

/// Бит 6 `s0_lo` (`BIT QQ15` в `cpl.asm:37`): установлен — 4 токена в имени,
/// сброшен — 3 токена (`cpl.asm:32-44`).
pub const FOUR_TOKENS_BIT: u8 = 0x40;

/// Таблица двухбуквенных токенов `QQ16`, индекс = номер токена − 128
/// (`qq16.asm:24-55`). Индекс 0 = токен 128 = "AL" в именах систем никогда не
/// участвует: по `cpl.asm:58-59` значение `s2_hi & %11111` равное 0 пропускается.
pub const QQ16_TOKENS: [&str; NAME_TOKEN_COUNT] = [
    "AL", "LE", "XE", "GE", "ZA", "CE", "BI", "SO", "US", "ES", "AR", "MA", "IN", "DI", "RE", "A?", "ER", "AT",
    "EN", "BE", "RA", "LA", "VE", "TI", "ED", "OR", "QU", "AN", "TE", "IS", "RI", "ON",
];

/// Максимальная длина имени системы: 4 токена по 2 символа (`cpl.asm:32-44`).
pub const MAX_NAME_LENGTH: usize = 8;

/// Число галактик: `QQ21` циклически возвращается к исходным сидам после 8
/// galactic jumps (`ghy.asm:191-239`, `qq21.asm:9-12`).
pub const GALAXY_COUNT_CYCLE: u8 = 8;

/// Точка прибытия в новую галактику: `(QQ9, QQ10) = (96, 96)` (`ghy.asm:270-276`),
/// после чего `TT111` выбирает ближайшую систему.
pub const GALACTIC_HYPERSPACE_ARRIVE: (u8, u8) = (96, 96);

/// Имя системы, чьи сида лежат в `seeds` — ровно `cpl.asm:17-98`.
///
/// ```text
/// TT53: QQ15 -> QQ19   (backup 6 байтов сидов)
/// LDY #3; BIT QQ15; BVS skip DEY; DEY      -> 4 итерации, если бит 6 s0_lo = 1
/// LDA QQ15+5; AND #%00011111; BEQ skip     -> token = s2_hi & %11111, 0 -> пропуск
/// ORA #%10000000; JSR TT27                 -> токен 128+token -> пара букв из QQ16
/// JSR TT54; DEC T; BPL TT55                -> токен читается ДО твиста
/// TT56: QQ19 -> QQ15   (restore)
/// ```
///
/// Токен снимается с текущего `s2_hi` до твиста на каждой итерации, поэтому
/// Lave (сида системы 7) даёт ровно `LA`, `VE`, а третья итерация печатает
/// ничего: `s2_hi = $00` → токен 0.
///
/// `cpl.asm` сохраняет сида в `QQ19` и восстанавливает их в конце; здесь то же
/// самое делает копия: входные `seeds` не мутируются.
#[must_use]
pub fn system_name(seeds: &Seeds) -> String {
    // TT53 (cpl.asm:19-31): backup QQ15 -> QQ19.
    let backup = *seeds;
    let mut current = *seeds;

    // cpl.asm:32-44: LDY #3, BIT QQ15, DEY только если бит 6 s0_lo сброшен.
    let iterations = if current.s0 as u8 & FOUR_TOKENS_BIT == 0 {
        3
    } else {
        4
    };

    let mut name = String::with_capacity(MAX_NAME_LENGTH);
    for _ in 0..iterations {
        // cpl.asm:55-64: LDA QQ15+5 (s2_hi); AND #%00011111.
        let token = ((current.s2 >> 8) as u8) & NAME_TOKEN_MASK;
        if token != 0 {
            // cpl.asm:61-68: ORA #%10000000 (токен 129..159) и печать пары букв.
            name.push_str(QQ16_TOKENS[usize::from(token)]);
        }
        // cpl.asm:76: JSR TT54.
        current.twist();
    }

    // TT56 (cpl.asm:82-95): restore QQ19 -> QQ15. Входная копия не менялась,
    // так что сида вызывающей стороны остались ровно теми же, что и в QQ19.
    debug_assert_eq!(*seeds, backup, "cpl сохраняет QQ15 через QQ19");
    name
}

/// Один galactic hyperspace jump: `G1` из `ghy.asm:227-239`.
///
/// ```text
/// LDA QQ21,X ; ASL A   -> C = бит 7 байта
/// ROL QQ21,X           -> байт = (байт << 1) | C
/// ```
///
/// Каждый из 6 байтов `QQ21` заворачивается влево внутри себя
/// (`01234567 -> 12345670`), поэтому 8 прыжков возвращают исходные сида
/// (`qq21.asm:9-12`).
#[must_use]
pub fn rotate_galaxy_seeds(seeds: Seeds) -> Seeds {
    let bytes = seeds.to_bytes();
    Seeds::from_bytes(core::array::from_fn(|i| bytes[i].rotate_left(1)))
}

/// Сида галактики (`QQ21`) после `jumps` galactic jumps от галактики 0
/// (`GALAXY0_SEEDS` = `QQ21` галактики 0, `na_per_cent-na2_per_cent.asm:121-123`).
///
/// Счётчик цикличен: `galaxy_seeds_after_jumps(n + 8) == galaxy_seeds_after_jumps(n)`.
#[must_use]
pub fn galaxy_seeds_after_jumps(jumps: u8) -> Seeds {
    let mut seeds = GALAXY0_SEEDS;
    for _ in 0..(jumps % GALAXY_COUNT_CYCLE) {
        seeds = rotate_galaxy_seeds(seeds);
    }
    seeds
}

/// Счётчик галактики после прыжка (`ghy.asm:204-210`, cassette):
/// `INC GCNT; LDA GCNT; AND #7; STA GCNT` — то есть `(GCNT + 1) & 7`,
/// галактики 0..7 (`GALAXY_COUNT_CYCLE`).
#[must_use]
pub const fn next_galaxy_count(gcnt: u8) -> u8 {
    (gcnt + 1) & (GALAXY_COUNT_CYCLE - 1)
}
