//! Станция Coriolis: blueprint из ship_coriolis.asm (T09-A).
//!
//! Значения переписаны дословно из
//! `library/common/main/variable/ship_coriolis.asm` (блоки
//! `SHIP_CORIOLIS_VERTICES`, `SHIP_CORIOLIS_EDGES`, `SHIP_CORIOLIS_FACES`).
//! Только целые поля и никаких внешних зависимостей, как в 6502-исходнике.

use crate::ships::{ShipBlueprint, ShipEdge, ShipFace, ShipVertex};

/// Вершины станции, в порядке строк asm 0..15.
pub const CORIOLIS_VERTICES: [ShipVertex; 16] = [
    ShipVertex {
        x: 160,
        y: 0,
        z: 160,
        faces: [0, 1, 2, 6],
        visibility: 31,
    },
    ShipVertex {
        x: 0,
        y: 160,
        z: 160,
        faces: [0, 2, 3, 8],
        visibility: 31,
    },
    ShipVertex {
        x: -160,
        y: 0,
        z: 160,
        faces: [0, 3, 4, 7],
        visibility: 31,
    },
    ShipVertex {
        x: 0,
        y: -160,
        z: 160,
        faces: [0, 1, 4, 5],
        visibility: 31,
    },
    ShipVertex {
        x: 160,
        y: -160,
        z: 0,
        faces: [1, 5, 6, 10],
        visibility: 31,
    },
    ShipVertex {
        x: 160,
        y: 160,
        z: 0,
        faces: [2, 6, 8, 11],
        visibility: 31,
    },
    ShipVertex {
        x: -160,
        y: 160,
        z: 0,
        faces: [3, 7, 8, 12],
        visibility: 31,
    },
    ShipVertex {
        x: -160,
        y: -160,
        z: 0,
        faces: [4, 5, 7, 9],
        visibility: 31,
    },
    ShipVertex {
        x: 160,
        y: 0,
        z: -160,
        faces: [6, 10, 11, 13],
        visibility: 31,
    },
    ShipVertex {
        x: 0,
        y: 160,
        z: -160,
        faces: [8, 11, 12, 13],
        visibility: 31,
    },
    ShipVertex {
        x: -160,
        y: 0,
        z: -160,
        faces: [7, 9, 12, 13],
        visibility: 31,
    },
    ShipVertex {
        x: 0,
        y: -160,
        z: -160,
        faces: [5, 9, 10, 13],
        visibility: 31,
    },
    // Вершины 12..15 — стыковочный слот (DEVIATION T09-A-2): грани 0,0,0,0.
    ShipVertex {
        x: 10,
        y: -30,
        z: 160,
        faces: [0, 0, 0, 0],
        visibility: 30,
    },
    ShipVertex {
        x: 10,
        y: 30,
        z: 160,
        faces: [0, 0, 0, 0],
        visibility: 30,
    },
    ShipVertex {
        x: -10,
        y: 30,
        z: 160,
        faces: [0, 0, 0, 0],
        visibility: 30,
    },
    ShipVertex {
        x: -10,
        y: -30,
        z: 160,
        faces: [0, 0, 0, 0],
        visibility: 30,
    },
];

/// Рёбра станции, в порядке строк asm 0..27.
pub const CORIOLIS_EDGES: [ShipEdge; 28] = [
    ShipEdge {
        from: 0,
        to: 3,
        faces: [0, 1],
        visibility: 31,
    },
    ShipEdge {
        from: 0,
        to: 1,
        faces: [0, 2],
        visibility: 31,
    },
    ShipEdge {
        from: 1,
        to: 2,
        faces: [0, 3],
        visibility: 31,
    },
    ShipEdge {
        from: 2,
        to: 3,
        faces: [0, 4],
        visibility: 31,
    },
    ShipEdge {
        from: 3,
        to: 4,
        faces: [1, 5],
        visibility: 31,
    },
    ShipEdge {
        from: 0,
        to: 4,
        faces: [1, 6],
        visibility: 31,
    },
    ShipEdge {
        from: 0,
        to: 5,
        faces: [2, 6],
        visibility: 31,
    },
    ShipEdge {
        from: 5,
        to: 1,
        faces: [2, 8],
        visibility: 31,
    },
    ShipEdge {
        from: 1,
        to: 6,
        faces: [3, 8],
        visibility: 31,
    },
    ShipEdge {
        from: 2,
        to: 6,
        faces: [3, 7],
        visibility: 31,
    },
    ShipEdge {
        from: 2,
        to: 7,
        faces: [4, 7],
        visibility: 31,
    },
    ShipEdge {
        from: 3,
        to: 7,
        faces: [4, 5],
        visibility: 31,
    },
    ShipEdge {
        from: 8,
        to: 11,
        faces: [10, 13],
        visibility: 31,
    },
    ShipEdge {
        from: 8,
        to: 9,
        faces: [11, 13],
        visibility: 31,
    },
    ShipEdge {
        from: 9,
        to: 10,
        faces: [12, 13],
        visibility: 31,
    },
    ShipEdge {
        from: 10,
        to: 11,
        faces: [9, 13],
        visibility: 31,
    },
    ShipEdge {
        from: 4,
        to: 11,
        faces: [5, 10],
        visibility: 31,
    },
    ShipEdge {
        from: 4,
        to: 8,
        faces: [6, 10],
        visibility: 31,
    },
    ShipEdge {
        from: 5,
        to: 8,
        faces: [6, 11],
        visibility: 31,
    },
    ShipEdge {
        from: 5,
        to: 9,
        faces: [8, 11],
        visibility: 31,
    },
    ShipEdge {
        from: 6,
        to: 9,
        faces: [8, 12],
        visibility: 31,
    },
    ShipEdge {
        from: 6,
        to: 10,
        faces: [7, 12],
        visibility: 31,
    },
    ShipEdge {
        from: 7,
        to: 10,
        faces: [7, 9],
        visibility: 31,
    },
    ShipEdge {
        from: 7,
        to: 11,
        faces: [5, 9],
        visibility: 31,
    },
    // Рёбра 24..27 — контур стыковочного слота (DEVIATION T09-A-2).
    ShipEdge {
        from: 12,
        to: 13,
        faces: [0, 0],
        visibility: 30,
    },
    ShipEdge {
        from: 13,
        to: 14,
        faces: [0, 0],
        visibility: 30,
    },
    ShipEdge {
        from: 14,
        to: 15,
        faces: [0, 0],
        visibility: 30,
    },
    ShipEdge {
        from: 15,
        to: 12,
        faces: [0, 0],
        visibility: 30,
    },
];

/// Нормали граней станции, в порядке строк asm 0..13.
///
/// Ненормированные компоненты, как в исходнике: `CORIOLIS_NORMAL_SCALE` задаёт
/// масштаб.
pub const CORIOLIS_FACES: [ShipFace; 14] = [
    ShipFace {
        normal_x: 0,
        normal_y: 0,
        normal_z: 160,
        visibility: 31,
    },
    ShipFace {
        normal_x: 107,
        normal_y: -107,
        normal_z: 107,
        visibility: 31,
    },
    ShipFace {
        normal_x: 107,
        normal_y: 107,
        normal_z: 107,
        visibility: 31,
    },
    ShipFace {
        normal_x: -107,
        normal_y: 107,
        normal_z: 107,
        visibility: 31,
    },
    ShipFace {
        normal_x: -107,
        normal_y: -107,
        normal_z: 107,
        visibility: 31,
    },
    ShipFace {
        normal_x: 0,
        normal_y: -160,
        normal_z: 0,
        visibility: 31,
    },
    ShipFace {
        normal_x: 160,
        normal_y: 0,
        normal_z: 0,
        visibility: 31,
    },
    ShipFace {
        normal_x: -160,
        normal_y: 0,
        normal_z: 0,
        visibility: 31,
    },
    ShipFace {
        normal_x: 0,
        normal_y: 160,
        normal_z: 0,
        visibility: 31,
    },
    ShipFace {
        normal_x: -107,
        normal_y: -107,
        normal_z: -107,
        visibility: 31,
    },
    ShipFace {
        normal_x: 107,
        normal_y: -107,
        normal_z: -107,
        visibility: 31,
    },
    ShipFace {
        normal_x: 107,
        normal_y: 107,
        normal_z: -107,
        visibility: 31,
    },
    ShipFace {
        normal_x: -107,
        normal_y: 107,
        normal_z: -107,
        visibility: 31,
    },
    ShipFace {
        normal_x: 0,
        normal_y: 0,
        normal_z: -160,
        visibility: 31,
    },
];

/// Масштаб нормалей: asm хранит байт 0 (`Normals are scaled by = 2^0 = 1`),
/// поэтому эффективный множитель равен 1.
pub const CORIOLIS_NORMAL_SCALE: u8 = 1;

/// Дистанция видимости станции (`Visibility distance = 120`).
pub const STATION_VISIBILITY: u16 = 120;

/// Максимальная энергия станции (`Max. energy = 240`).
pub const STATION_ENERGY: u16 = 240;

/// Целевая площадь станции (`Targetable area = 160 * 160`).
pub const STATION_AREA: u32 = 160 * 160;

/// Максимальная скорость станции (`Max. speed = 0`).
pub const STATION_SPEED: u8 = 0;

/// Число вершин станции: `96 / 6 = 16`.
pub const STATION_VERTEX_COUNT: usize = 16;

/// Число рёбер станции: `28`.
pub const STATION_EDGE_COUNT: usize = 28;

/// Число граней станции: `56 / 4 = 14`.
pub const STATION_FACE_COUNT: usize = 14;

/// Blueprint станции Coriolis.
#[must_use]
pub fn coriolis() -> ShipBlueprint {
    ShipBlueprint {
        vertices: &CORIOLIS_VERTICES,
        edges: &CORIOLIS_EDGES,
        faces: &CORIOLIS_FACES,
        normal_scale: CORIOLIS_NORMAL_SCALE,
    }
}
