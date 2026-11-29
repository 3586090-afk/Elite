//! Ship geometry as stored in the reference tables.
//!
//! Values are copied verbatim from `library/common/main/variable/ship_viper.asm`
//! (vertex / edge / normal blocks). Raw integer fields only, exactly like the
//! 6502 source: no floating point and no external crates.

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
///
/// The three geometry tables are borrowed `'static` slices, so a blueprint can
/// describe any number of vertices, edges and faces: nothing here is tied to
/// the Viper counts. The reference tables themselves stay plain arrays and are
/// exposed through [`viper`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ShipBlueprint {
    pub vertices: &'static [ShipVertex],
    pub edges: &'static [ShipEdge],
    pub faces: &'static [ShipFace],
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

/// Normal scale exponent recorded by the source: `ship_viper.asm` stores
/// `EQUB 1` with the comment `Normals are scaled by = 2^1 = 2`, so this field
/// holds the exponent, not the multiplier.
pub const VIPER_NORMAL_SCALE: u8 = 1;

/// The Viper blueprint assembled from the reference tables.
#[must_use]
pub fn viper() -> ShipBlueprint {
    ShipBlueprint {
        vertices: &VIPER_VERTICES,
        edges: &VIPER_EDGES,
        faces: &VIPER_FACES,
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

/// Orientation matrix: every element is `256 * component` of a unit vector,
/// so applying it needs a shift by 8 (see `project_ship`).
pub type Matrix3 = [[i16; 3]; 3];

/// Identity orientation.
pub const IDENTITY: Matrix3 = [[256, 0, 0], [0, 256, 0], [0, 0, 256]];

/// Half turn around the vertical axis.
pub const YAW_180: Matrix3 = [[-256, 0, 0], [0, 256, 0], [0, 0, -256]];

/// 45 degree yaw.
pub const YAW_45: Matrix3 = [[181, 0, 181], [0, 256, 0], [-181, 0, 181]];

/// -45 degree pitch.
pub const PITCH_MINUS_45: Matrix3 = [[256, 0, 0], [0, 181, 181], [0, -181, 181]];

/// 90 degree roll.
pub const ROLL_90: Matrix3 = [[0, -256, 0], [256, 0, 0], [0, 0, 256]];

/// Pose of a ship: centre in fine units plus its orientation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ShipPose {
    pub centre: [i32; 3],
    pub orientation: Matrix3,
}

/// Why the whole ship was rejected by the 45 degree field-of-view test.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CullReason {
    Behind,
    Far,
    OutsideFovX,
    OutsideFovY,
}

/// Screen point: `(x, y)` in the 256x192 projection frame (may leave it, see
/// DEVIATION T06-3).
pub type ScreenPoint = (i32, i32);

/// Visible wireframe edge: table index plus both screen endpoints.
pub type ProjectedEdge = (u8, ScreenPoint, ScreenPoint);

/// Result of projecting one ship with geometry of any size: cull reason,
/// per-face visibility, screen vertices and the visible wireframe edges (edge
/// index plus both screen endpoints). Every vector has exactly the length of
/// the matching blueprint table.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProjectedShape {
    pub cull: Option<CullReason>,
    pub faces: Vec<bool>,
    pub vertices: Vec<ScreenPoint>,
    pub edges: Vec<ProjectedEdge>,
}

/// Result of projecting one ship: cull reason, visible faces, screen vertices
/// and the visible wireframe edges (edge index plus both screen endpoints).
///
/// Fixed-size view of [`ProjectedShape`] for the 15-vertex / 7-face Viper
/// tables, kept for the renderer and the reference fixture.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShipProjection {
    pub cull: Option<CullReason>,
    pub faces: [bool; 7],
    pub vertices: [ScreenPoint; 15],
    pub edges: Vec<ProjectedEdge>,
}

/// Integer division truncating towards zero, exactly like Rust `/` on `i32`.
#[must_use]
pub fn tdiv(a: i32, b: i32) -> i32 {
    a / b
}

/// Shift `p` down until every component fits in a signed byte, then enforce the
/// minimum depth `z >= 4` (LL140 rule).
#[must_use]
pub fn normalise_point(p: [i32; 3]) -> [i32; 3] {
    let mut q = p;
    for _ in 0..16 {
        let biggest = q[0].abs().max(q[1].abs()).max(q[2].abs());
        if biggest <= 255 {
            break;
        }
        q = [q[0] >> 1, q[1] >> 1, q[2] >> 1];
    }
    if q[2] < 4 {
        q[2] = 4;
    }
    q
}

/// Apply the orientation matrix to a ship-space vector: `(m * v) >> 8`.
fn rotate(m: &Matrix3, v: [i16; 3]) -> [i32; 3] {
    let mut out = [0i32; 3];
    for (row, matrix_row) in m.iter().enumerate() {
        let mut sum: i32 = 0;
        for (coefficient, component) in matrix_row.iter().zip(v.iter()) {
            sum += i32::from(*coefficient) * i32::from(*component);
        }
        out[row] = sum >> 8;
    }
    out
}

/// Project a whole ship of any size according to the reference pipeline:
/// whole-ship culling, per-vertex screen coordinates, back-face visibility and
/// edge visibility. Vector lengths follow the blueprint table lengths.
#[must_use]
pub fn project_shape(shape: &ShipBlueprint, pose: &ShipPose) -> ProjectedShape {
    let centre = pose.centre;
    let cull = if centre[2] <= 0 {
        Some(CullReason::Behind)
    } else if (centre[2] >> 8) >= 192 {
        Some(CullReason::Far)
    } else if centre[0].abs() >= centre[2] {
        Some(CullReason::OutsideFovX)
    } else if centre[1].abs() >= centre[2] {
        Some(CullReason::OutsideFovY)
    } else {
        None
    };

    let mut vertices = Vec::with_capacity(shape.vertices.len());
    for vertex in shape.vertices {
        let rotated = rotate(&pose.orientation, [vertex.x, vertex.y, vertex.z]);
        let point = [
            centre[0] + rotated[0],
            centre[1] + rotated[1],
            centre[2] + rotated[2],
        ];
        let q = normalise_point(point);
        vertices.push((128 + tdiv(256 * q[0], q[2]), 96 - tdiv(256 * q[1], q[2])));
    }

    let mut faces = Vec::with_capacity(shape.faces.len());
    for face in shape.faces {
        if cull.is_some() {
            faces.push(false);
            continue;
        }
        let normal = rotate(
            &pose.orientation,
            [face.normal_x, face.normal_y, face.normal_z],
        );
        let dot = i64::from(normal[0]) * i64::from(centre[0])
            + i64::from(normal[1]) * i64::from(centre[1])
            + i64::from(normal[2]) * i64::from(centre[2]);
        faces.push(dot < 0);
    }

    let mut edges = Vec::new();
    if cull.is_none() {
        for (index, edge) in shape.edges.iter().enumerate() {
            let visible = faces[usize::from(edge.faces[0])] || faces[usize::from(edge.faces[1])];
            if visible {
                edges.push((
                    index as u8,
                    vertices[usize::from(edge.from)],
                    vertices[usize::from(edge.to)],
                ));
            }
        }
    }

    ProjectedShape {
        cull,
        faces,
        vertices,
        edges,
    }
}

/// Project the Viper-shaped ship according to the reference pipeline.
///
/// Fixed-size wrapper over [`project_shape`] used by the renderer and the
/// reference fixture: the blueprint must have the Viper table sizes (15
/// vertices, 7 faces), which `viper()` guarantees.
#[must_use]
pub fn project_ship(shape: &ShipBlueprint, pose: &ShipPose) -> ShipProjection {
    let projected = project_shape(shape, pose);

    assert_eq!(
        projected.vertices.len(),
        15,
        "project_ship is Viper-shaped only: expected 15 vertices, got {}; use project_shape for other ships",
        projected.vertices.len()
    );
    assert_eq!(
        projected.faces.len(),
        7,
        "project_ship is Viper-shaped only: expected 7 faces, got {}; use project_shape for other ships",
        projected.faces.len()
    );

    let mut vertices = [(0i32, 0i32); 15];
    vertices.copy_from_slice(&projected.vertices);
    let mut faces = [false; 7];
    faces.copy_from_slice(&projected.faces);

    ShipProjection {
        cull: projected.cull,
        faces,
        vertices,
        edges: projected.edges,
    }
}

/// Names of the deterministic projection scenes, in fixture order.
pub const SCENE_NAMES: [&str; 9] = [
    "front",
    "rear",
    "near",
    "side",
    "outside_fov_x",
    "far",
    "behind",
    "yaw_45",
    "pitch_minus_45",
];

/// Pose of one of the deterministic scenes, or `None` for an unknown name.
#[must_use]
pub fn scene_pose(name: &str) -> Option<ShipPose> {
    let (centre, orientation) = match name {
        "front" => ([0, 0, 512], YAW_180),
        "rear" => ([0, 0, 512], IDENTITY),
        "near" => ([0, 0, 300], YAW_180),
        "side" => ([384, 0, 640], IDENTITY),
        "outside_fov_x" => ([640, 0, 640], IDENTITY),
        "far" => ([0, 0, 49152], IDENTITY),
        "behind" => ([0, 0, -500], IDENTITY),
        "yaw_45" => ([0, 0, 576], YAW_45),
        "pitch_minus_45" => ([0, 0, 512], PITCH_MINUS_45),
        _ => return None,
    };
    Some(ShipPose {
        centre,
        orientation,
    })
}
