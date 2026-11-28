//! Генерация систем галактики Elite: сиды, твисты, данные системы.
//!
//! Источники (эталонный репозиторий, только чтение):
//! * `library/common/main/subroutine/tt54.asm:35-67` — один твист сидов;
//! * `library/common/main/subroutine/tt20.asm:17-28` — четыре твиста = следующий номер системы;
//! * `library/common/main/subroutine/tt24.asm:28-124` — экономика, правительство, tech level, население, производительность;
//! * `library/common/main/subroutine/tt23.asm:524-528` и `library/common/main/subroutine/tt111.asm:93-96` — галактические координаты;
//! * `library/common/main/variable/na_per_cent-na2_per_cent.asm:118-123` — Lave и стартовые сиды галактики 0.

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
}
