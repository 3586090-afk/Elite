//! Ship geometry as stored in the reference tables.
//!
//! Values are copied verbatim from `library/common/main/variable/ship_viper.asm`
//! (vertex / edge / normal blocks). No floating point, no `unsafe`, no
//! external crates: raw integers only, exactly like the 6502 source.

/// Vertex: coordinates plus the up to four faces it belongs to.
///
/// Mirrors one entry of the vertex block in `ship_viper.asm`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ShipVertex {
    pub x: i16,
    pub y: i16,
    pub z: i16,
    pub faces: [u8; 4],
    pub visibility: u8,
}

/// Edge: two endpoint vertices plus the two faces it separates.
///
/// Mirrors one entry of the edge block in `ship_viper.asm`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ShipEdge {
    pub from: u8,
    pub to: u8,
    pub faces: [u8; 2],
    pub visibility: u8,
}

/// Face: unnormalised normal vector and the face visibility.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ShipFace {
    pub normal_x: i16,
    pub normal_y: i16,
    pub normal_z: i16,
    pub visibility: u8,
}

/// A whole ship: vertices, edges, face normals and the normal scale factor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ShipBlueprint {
    pub vertices: [ShipVertex; 15],
    pub edges: [ShipEdge; 20],
    pub faces: [ShipFace; 7],
    pub normal_scale: u8,
}

/// Viper vertices, in table order 0..14.
pub const VIPER_VERTICES: [ShipVertex; 15] = [
    ShipVertex {
        x: 0,
        y: 0,
        z: 72,
        faces: [1, 2, 3, 4],
        visibility: 31,
    },
    ShipVertex {
        x: 0,
        y: 16,
        z: 24,
        faces: [0, 1, 2, 2],
        visibility: 30,
    },
    ShipVertex {
        x: 0,
        y: -16,
        z: 24,
        faces: [3, 4, 5, 5],
        visibility: 30,
    },
    ShipVertex {
        x: 48,
        y: 0,
        z: -24,
        faces: [2, 4, 6, 6],
        visibility: 31,
    },
    ShipVertex {
        x: -48,
        y: 0,
        z: -24,
        faces: [1, 3, 6, 6],
        visibility: 31,
    },
    ShipVertex {
        x: 24,
        y: -16,
        z: -24,
        faces: [4, 5, 6, 6],
        visibility: 30,
    },
    ShipVertex {
        x: -24,
        y: -16,
        z: -24,
        faces: [5, 3, 6, 6],
        visibility: 30,
    },
    ShipVertex {
        x: 24,
        y: 16,
        z: -24,
        faces: [0, 2, 6, 6],
        visibility: 31,
    },
    ShipVertex {
        x: -24,
        y: 16,
        z: -24,
        faces: [0, 1, 6, 6],
        visibility: 31,
    },
    ShipVertex {
        x: -32,
        y: 0,
        z: -24,
        faces: [6, 6, 6, 6],
        visibility: 19,
    },
    ShipVertex {
        x: 32,
        y: 0,
        z: -24,
        faces: [6, 6, 6, 6],
        visibility: 19,
    },
    ShipVertex {
        x: 8,
        y: 8,
        z: -24,
        faces: [6, 6, 6, 6],
        visibility: 19,
    },
    ShipVertex {
        x: -8,
        y: 8,
        z: -24,
        faces: [6, 6, 6, 6],
        visibility: 19,
    },
    ShipVertex {
        x: -8,
        y: -8,
        z: -24,
        faces: [6, 6, 6, 6],
        visibility: 18,
    },
    ShipVertex {
        x: 8,
        y: -8,
        z: -24,
        faces: [6, 6, 6, 6],
        visibility: 18,
    },
];

/// Viper edges, in table order 0..19.
pub const VIPER_EDGES: [ShipEdge; 20] = [
    ShipEdge {
        from: 0,
        to: 3,
        faces: [2, 4],
        visibility: 31,
    },
    ShipEdge {
        from: 0,
        to: 1,
        faces: [1, 2],
        visibility: 30,
    },
    ShipEdge {
        from: 0,
        to: 2,
        faces: [3, 4],
        visibility: 30,
    },
    ShipEdge {
        from: 0,
        to: 4,
        faces: [1, 3],
        visibility: 31,
    },
    ShipEdge {
        from: 1,
        to: 7,
        faces: [0, 2],
        visibility: 30,
    },
    ShipEdge {
        from: 1,
        to: 8,
        faces: [0, 1],
        visibility: 30,
    },
    ShipEdge {
        from: 2,
        to: 5,
        faces: [4, 5],
        visibility: 30,
    },
    ShipEdge {
        from: 2,
        to: 6,
        faces: [3, 5],
        visibility: 30,
    },
    ShipEdge {
        from: 7,
        to: 8,
        faces: [0, 6],
        visibility: 31,
    },
    ShipEdge {
        from: 5,
        to: 6,
        faces: [5, 6],
        visibility: 30,
    },
    ShipEdge {
        from: 4,
        to: 8,
        faces: [1, 6],
        visibility: 31,
    },
    ShipEdge {
        from: 4,
        to: 6,
        faces: [3, 6],
        visibility: 30,
    },
    ShipEdge {
        from: 3,
        to: 7,
        faces: [2, 6],
        visibility: 31,
    },
    ShipEdge {
        from: 3,
        to: 5,
        faces: [6, 4],
        visibility: 30,
    },
    ShipEdge {
        from: 9,
        to: 12,
        faces: [6, 6],
        visibility: 19,
    },
    ShipEdge {
        from: 9,
        to: 13,
        faces: [6, 6],
        visibility: 18,
    },
    ShipEdge {
        from: 10,
        to: 11,
        faces: [6, 6],
        visibility: 19,
    },
    ShipEdge {
        from: 10,
        to: 14,
        faces: [6, 6],
        visibility: 18,
    },
    ShipEdge {
        from: 11,
        to: 14,
        faces: [6, 6],
        visibility: 16,
    },
    ShipEdge {
        from: 12,
        to: 13,
        faces: [6, 6],
        visibility: 16,
    },
];

/// Viper face normals, in face order 0..6. Not normalised: they are stored
/// as raw components and `normal_scale` tells how they are scaled.
pub const VIPER_FACES: [ShipFace; 7] = [
    ShipFace {
        normal_x: 0,
        normal_y: 32,
        normal_z: 0,
        visibility: 31,
    },
    ShipFace {
        normal_x: -22,
        normal_y: 33,
        normal_z: 11,
        visibility: 31,
    },
    ShipFace {
        normal_x: 22,
        normal_y: 33,
        normal_z: 11,
        visibility: 31,
    },
    ShipFace {
        normal_x: -22,
        normal_y: -33,
        normal_z: 11,
        visibility: 31,
    },
    ShipFace {
        normal_x: 22,
        normal_y: -33,
        normal_z: 11,
        visibility: 31,
    },
    ShipFace {
        normal_x: 0,
        normal_y: -32,
        normal_z: 0,
        visibility: 31,
    },
    ShipFace {
        normal_x: 0,
        normal_y: 0,
        normal_z: -48,
        visibility: 31,
    },
];

/// Scale factor used when converting stored normals to unit vectors.
pub const VIPER_NORMAL_SCALE: u8 = 1;

/// The Viper blueprint assembled from the reference tables.
#[must_use]
pub fn viper() -> ShipBlueprint {
    ShipBlueprint {
        vertices: VIPER_VERTICES,
        edges: VIPER_EDGES,
        faces: VIPER_FACES,
        normal_scale: VIPER_NORMAL_SCALE,
    }
}

impl ShipBlueprint {
    /// Centroid of every vertex that lists `face` among its face slots.
    ///
    /// Division is integer division rounded toward zero. A face index that no
    /// vertex references yields `(0, 0, 0)` instead of dividing by zero.
    #[must_use]
    pub fn face_centroid(&self, face: usize) -> (i32, i32, i32) {
        let mut sum_x: i32 = 0;
        let mut sum_y: i32 = 0;
        let mut sum_z: i32 = 0;
        let mut count: i32 = 0;
        for vertex in self.vertices {
            if vertex
                .faces
                .iter()
                .any(|referenced| usize::from(*referenced) == face)
            {
                sum_x += i32::from(vertex.x);
                sum_y += i32::from(vertex.y);
                sum_z += i32::from(vertex.z);
                count += 1;
            }
        }
        if count == 0 {
            return (0, 0, 0);
        }
        (sum_x / count, sum_y / count, sum_z / count)
    }
}
