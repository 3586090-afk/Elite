//! Генератор псевдослучайных чисел Elite: `DORND` / `DORND2`.
//!
//! Источник: `library/common/main/subroutine/dornd.asm:32-57`. Состояние —
//! четыре байта `RAND..RAND+3` из `library/common/main/variable/rand.asm:1-4`.
//!
//! Состояние раскручивает две последовательности («feeder» из RAND и RAND+2 и
//! main из RAND+1 и RAND+3). Двойной DORND даёт сдвиг обеих последовательностей
//! на один шаг, поэтому `X` равен значению `A`, полученному на прошлом вызове.

/// Начальные значения `RAND` эталонной галактики (`EQUD &6C785349`).
pub const DEFAULT_SEED: [u8; 4] = [0x49, 0x53, 0x78, 0x6C];

/// Одна итерация `DORND`: A, X и флаг C на выходе.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dornd {
    /// Значение A (младший байт суммы main-последовательности).
    pub a: u8,
    /// Значение X: A, полученный на предыдущем вызове.
    pub x: u8,
    /// Флаг C по итогам второй ADC.
    pub carry: bool,
}

/// Состояние генератора: байты `RAND`, `RAND+1`, `RAND+2`, `RAND+3`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rng {
    state: [u8; 4],
}

impl Rng {
    /// Генератор с явным начальным состоянием.
    #[must_use]
    pub fn new(seed: [u8; 4]) -> Self {
        Self { state: seed }
    }

    /// Генератор с эталонным состоянием `DEFAULT_SEED`.
    #[must_use]
    pub fn with_default_seed() -> Self {
        Self::new(DEFAULT_SEED)
    }

    /// Текущее состояние `RAND..RAND+3`.
    #[must_use]
    pub fn state(&self) -> [u8; 4] {
        self.state
    }

    /// Одна итерация `DORND` (см. `library/common/main/subroutine/dornd.asm:41-57`).
    ///
    /// Порядок промежуточных переносов важен: C, который выставляет `ROL A`,
    /// участвует в первом `ADC RAND+2`, а перенос из этого первого `ADC`
    /// участвует во втором `ADC RAND+3`.
    ///
    /// Проверенный факт: флаг C на входе на результат не влияет — первая же
    /// инструкция `ROL A` перезаписывает его битом 7 из `RAND`, поэтому
    /// `dornd` и `dornd2` дают одинаковые значения.
    #[must_use]
    pub fn dornd(&mut self) -> Dornd {
        // LDA RAND / ROL A / TAX
        let a = self.state[0];
        let c1 = u16::from(a >> 7);
        // ROL A без учёта переноса = (A << 1) mod 256; u8 уже арифметика по модулю 256.
        let a2 = a.wrapping_add(a);
        let x = a2;

        // ADC RAND+2 / STA RAND / STX RAND+2
        let s = u16::from(a2) + u16::from(self.state[2]) + c1;
        self.state[0] = s as u8;
        self.state[2] = x;
        let c2 = u16::from(s > 0xFF);

        // LDA RAND+1 / TAX / ADC RAND+3 / STA RAND+1 / STX RAND+3
        let a3 = self.state[1];
        let x2 = a3;
        let t = u16::from(a3) + u16::from(self.state[3]) + c2;
        self.state[1] = t as u8;
        self.state[3] = x2;

        Dornd {
            a: t as u8,
            x: x2,
            carry: t > 0xFF,
        }
    }

    /// Одна итерация `DORND2` (`CLC` перед `DORND`,
    /// `library/common/main/subroutine/dornd.asm:34-39`).
    ///
    /// `CLC` вырожден: `ROL A` в начале `DORND` перезаписывает флаг C битом 7
    /// из `RAND`, поэтому результат совпадает с `dornd` побайтово. Отдельное
    /// имя оставлено для читаемости и для сверки с эталоном.
    #[must_use]
    pub fn dornd2(&mut self) -> Dornd {
        self.dornd()
    }
}
