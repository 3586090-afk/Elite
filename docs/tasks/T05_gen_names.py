#!/usr/bin/env python3
"""T05: независимая Python-модель 6502-последовательностей для имён систем и
galactic hyperdrive. Генерирует crates/elite_core/tests/data/names_expected.rs.

Модель повторяет НЕ Rust-код, а отдельные 6502-инструкции эталона
(library/common/main, cassette-вариант), побайтово, с флагом переноса C:

* cpl.asm:17-98   (.cpl / TT53 / TT55 / TT56)    — длина имени + токены + backup/restore
* tt54.asm:35-67  (.TT54)                        — один твист сидов
* tt20.asm:17-28  (.TT20)                        — 4 твиста = следующий номер системы
* qq16.asm:22-55  (.QQ16)                        — таблица двухбуквенных токенов 128..159
* ghy.asm:191-239 (G1)                           — ROL каждого из 6 байтов QQ21 + GCNT mod 8
* na_per_cent-na2_per_cent.asm:118-123           — QQ15/QQ21 галактики 0 = &5A4A,&0248,&B753

Порядок байтов в памяти (little-endian, как EQUW):
QQ15+0 = s0_lo, +1 = s0_hi, +2 = s1_lo, +3 = s1_hi, +4 = s2_lo, +5 = s2_hi.

Запуск:  python docs/tasks/T05_gen_names.py
"""

from pathlib import Path

# ---------------------------------------------------------------------------
# Память: 6 байтов сидов. Все арифметические шаги — побайтовые, с явным C.
# ---------------------------------------------------------------------------


def twist(b: list[int]) -> list[int]:
    """tt54.asm:35-67.

    LDA QQ15 / CLC / ADC QQ15+2 / TAX   -> X = tmp_lo = s0_lo + s1_lo
    LDA QQ15+1 / ADC QQ15+3 / TAY       -> Y = tmp_hi = s0_hi + s1_hi + C
    LDA QQ15+2 / STA QQ15               -> s0_lo = s1_lo
    LDA QQ15+3 / STA QQ15+1             -> s0_hi = s1_hi
    LDA QQ15+5 / STA QQ15+3             -> s1_hi = s2_hi
    LDA QQ15+4 / STA QQ15+2             -> s1_lo = s2_lo
    CLC / TXA / ADC QQ15+2 / STA QQ15+4 -> s2_lo = tmp_lo + s1_lo(=old s2_lo)
    TYA / ADC QQ15+3 / STA QQ15+5       -> s2_hi = tmp_hi + s1_hi(=old s2_hi) + C
    """
    lo = b[0] + b[2]
    tmp_lo = lo & 0xFF
    c = lo >> 8

    hi = b[1] + b[3] + c
    tmp_hi = hi & 0xFF

    # s0 = s1, s1 = s2 (старые значения читаются до перезаписи s2)
    s0_lo, s0_hi = b[2], b[3]
    s1_lo, s1_hi = b[4], b[5]

    lo2 = tmp_lo + s1_lo          # CLC: перенос от сложения tmp_lo сброшен
    s2_lo = lo2 & 0xFF
    c2 = lo2 >> 8

    s2_hi = (tmp_hi + s1_hi + c2) & 0xFF

    return [s0_lo, s0_hi, s1_lo, s1_hi, s2_lo, s2_hi]


# ---------------------------------------------------------------------------
# cpl.asm + qq16.asm: печать имени системы.
# ---------------------------------------------------------------------------

# QQ16, токены 128..159 (qq16.asm:24-55). Индекс = токен - 128.
QQ16 = [
    "AL",  # 128
    "LE",  # 129
    "XE",  # 130
    "GE",  # 131
    "ZA",  # 132
    "CE",  # 133
    "BI",  # 134
    "SO",  # 135
    "US",  # 136
    "ES",  # 137
    "AR",  # 138
    "MA",  # 139
    "IN",  # 140
    "DI",  # 141
    "RE",  # 142
    "A?",  # 143
    "ER",  # 144
    "AT",  # 145
    "EN",  # 146
    "BE",  # 147
    "RA",  # 148
    "LA",  # 149
    "VE",  # 150
    "TI",  # 151
    "ED",  # 152
    "OR",  # 153
    "QU",  # 154
    "AN",  # 155
    "TE",  # 156
    "IS",  # 157
    "RI",  # 158
    "ON",  # 159
]


def system_name(b: list[int]) -> str:
    """cpl.asm:17-98 (имя системы, чей сид в QQ15).

    LDY #3 / BIT QQ15 / BVS P%+3 / DEY  -> 4 итерации, если бит 6 s0_lo = 1,
                                           иначе 3 итерации.
    LDA QQ15+5 / AND #%00011111 / BEQ   -> token = s2_hi & %11111; 0 -> пропуск.
    ORA #%10000000 / JSR TT27           -> токен 128+token -> пара букв из QQ16.
    JSR TT54 / DEC T / BPL TT55         -> ТОКЕН ЧИТАЕТСЯ ДО твиста на каждой итерации.
    QQ19 backup/restore -> исходный сид не мутируется (здесь — чистая функция).
    """
    iterations = 4 if (b[0] & 0x40) else 3
    s = list(b)
    name = ""
    for _ in range(iterations):
        token = s[5] & 0x1F
        if token != 0:
            name += QQ16[token]
        s = twist(s)
    return name


def system_seeds(galaxy: list[int], index: int) -> list[int]:
    """tt20.asm:17-28 — один шаг нумерации систем = 4 твиста."""
    s = list(galaxy)
    for _ in range(index * 4):
        s = twist(s)
    return s


# ---------------------------------------------------------------------------
# ghy.asm:191-239 — galactic hyperspace.
# ---------------------------------------------------------------------------


def galactic_jump(b: list[int]) -> list[int]:
    """G1 (ghy.asm:227-239) для X = 5..0, то есть для всех 6 байтов QQ21.

    LDA QQ21,X / ASL A   -> C = бит 7 байта
    ROL QQ21,X           -> байт = (байт << 1) | C  (циклический сдвиг влево)
    """
    return [((x << 1) | (x >> 7)) & 0xFF for x in b]


def next_galaxy(gcnt: int) -> int:
    """ghy.asm:204-210 (cassette): INC GCNT; AND #7."""
    return (gcnt + 1) & 7


GALAXY0_QQ21 = [0x4A, 0x5A, 0x48, 0x02, 0x53, 0xB7]  # &5A4A, &0248, &B753 (little-endian)

OUT_PATH = Path(__file__).resolve().parents[2] / "crates" / "elite_core" / "tests" / "data" / "names_expected.rs"


def u8s(b: list[int]) -> str:
    return ", ".join(f"0x{x:02X}" for x in b)


def main() -> None:
    names = [system_name(system_seeds(GALAXY0_QQ21, i)) for i in range(256)]

    galaxies: list[list[int]] = [list(GALAXY0_QQ21)]
    for _ in range(7):
        galaxies.append(galactic_jump(galaxies[-1]))

    lines: list[str] = []
    lines.append("// GENERATED FILE - независимая Python-модель 6502-инструкций эталона.")
    lines.append("// Прогенератор: docs/tasks/T05_gen_names.py (модель cpl.asm:17-98, tt54.asm:35-67,")
    lines.append("// tt20.asm:17-28, qq16.asm:22-55, ghy.asm:191-239). Правки руками запрещены.")
    lines.append("")
    lines.append("/// Имена 256 систем галактики 0, индекс = номер системы (TT20 = 4 твиста на систему).")
    lines.append("/// Источник: cpl.asm + qq16.asm, сиды системы — GALAXY0_SEEDS + 4 * index твистов.")
    lines.append("pub const NAMES_GALAXY0: [&str; 256] = [")
    for i, n in enumerate(names):
        lines.append(f'    "{n}", // system {i}')
    lines.append("];")
    lines.append("")
    lines.append("/// QQ21 (6 байтов сидов галактики) после 0..7 galactic jumps (`ghy.asm:227-239`).")
    lines.append("/// [0] = галактика 0 (Tibedied), [1] = после одного прыжка, ..., [7] = галактика 7.")
    lines.append("pub const GALAXY_SEEDS_BY_JUMPS: [[u8; 6]; 8] = [")
    for g in galaxies:
        lines.append(f"    [{u8s(g)}],")
    lines.append("];")
    lines.append("")
    lines.append("/// Точка входа в галактику после galactic jump: (QQ9, QQ10) = (96, 96)")
    lines.append("/// (`ghy.asm:270-276`), GCNT = (GCNT + 1) & 7 (`ghy.asm:204-210`).")
    lines.append("pub const GALAXY_ARRIVE_X: u8 = 96;")
    lines.append("pub const GALAXY_ARRIVE_Y: u8 = 96;")
    lines.append("pub const GALAXY_COUNT_AFTER_JUMP: [u8; 8] = [")
    lines.append("    " + ", ".join(str(next_galaxy(g)) for g in range(8)) + ",")
    lines.append("];")
    lines.append("")

    OUT_PATH.write_text("\n".join(lines), encoding="utf-8")

    # Быстрая самопроверка ожиданий, известной из Т01.
    print(f"system 0  = {names[0]}")
    print(f"system 7  = {names[7]}")
    print(f"names 0..15 = {names[:16]}")
    print(f"galaxy0 seeds = {u8s(galaxies[0])}")
    print(f"galaxy1 seeds = {u8s(galaxies[1])}")
    print(f"galaxy8 == galaxy0: {galactic_jump(galaxies[7]) == galaxies[0]}")
    print(f"wrote {OUT_PATH}")


if __name__ == "__main__":
    main()
