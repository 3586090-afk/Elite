//! Viper geometry invariants, checked against the reference tables.
//!
//! Data comes from `library/common/main/variable/ship_viper.asm`; these tests
//! pin the exact numbers and the structural rules the 6502 renderer relies on.

use elite_core::ships::{
    viper, ShipVertex, VIPER_EDGES, VIPER_FACES, VIPER_NORMAL_SCALE, VIPER_VERTICES,
};

// Reference table: vertex index -> (x, y, z, faces, visibility).
const EXPECTED_VERTICES: [ShipVertex; 15] = [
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

// Reference table: face index -> (normal_x, normal_y, normal_z, visibility).
const EXPECTED_FACES: [(i16, i16, i16, u8); 7] = [
    (0, 32, 0, 31),
    (-22, 33, 11, 31),
    (22, 33, 11, 31),
    (-22, -33, 11, 31),
    (22, -33, 11, 31),
    (0, -32, 0, 31),
    (0, 0, -48, 31),
];

// [1] Table sizes and the normal scale factor.
#[test]
fn viper_has_reference_sizes() {
    let ship = viper();
    assert_eq!(ship.vertices.len(), 15);
    assert_eq!(ship.edges.len(), 20);
    assert_eq!(ship.faces.len(), 7);
    assert_eq!(VIPER_NORMAL_SCALE, 1);
    assert_eq!(ship.normal_scale, 1);
}

// [2] Every vertex and every face normal matches the reference numbers.
#[test]
fn vertices_and_normals_match_reference() {
    let ship = viper();
    assert_eq!(ship.vertices, EXPECTED_VERTICES);
    for (index, face) in ship.faces.iter().enumerate() {
        let got = (face.normal_x, face.normal_y, face.normal_z, face.visibility);
        assert_eq!(got, EXPECTED_FACES[index], "face {}", index);
    }
    assert_eq!(ship.faces, VIPER_FACES);
    assert_eq!(ship.vertices, VIPER_VERTICES);
    assert_eq!(ship.edges, VIPER_EDGES);
}

// [3] All stored indices are in range: endpoints < 15, face slots < 7.
#[test]
fn indices_are_in_range() {
    for (index, edge) in VIPER_EDGES.iter().enumerate() {
        assert!(edge.from < 15, "edge {} starts out of range", index);
        assert!(edge.to < 15, "edge {} ends out of range", index);
        for slot in edge.faces {
            assert!(slot < 7, "edge {} references face {}", index, slot);
        }
    }
    for (index, vertex) in VIPER_VERTICES.iter().enumerate() {
        for slot in vertex.faces {
            assert!(slot < 7, "vertex {} references face {}", index, slot);
        }
    }
}

// [4] Each face normal points away from the ship: dot(normal, centroid) > 0.
#[test]
fn face_normals_point_outward() {
    let ship = viper();
    for (index, face) in ship.faces.iter().enumerate() {
        let (cx, cy, cz) = ship.face_centroid(index);
        let dot = i64::from(face.normal_x) * i64::from(cx)
            + i64::from(face.normal_y) * i64::from(cy)
            + i64::from(face.normal_z) * i64::from(cz);
        assert!(dot > 0, "face {} has non-positive dot {}", index, dot);
    }
}

// [5] Every face is referenced by at least three vertices.
#[test]
fn every_face_has_at_least_three_vertices() {
    for face in 0..7 {
        let count = VIPER_VERTICES
            .iter()
            .filter(|vertex| vertex.faces.iter().any(|slot| usize::from(*slot) == face))
            .count();
        assert!(count >= 3, "face {} is used by {} vertices", face, count);
    }
}

// [6] No two edges connect the same pair of vertices.
#[test]
fn edge_endpoint_pairs_are_unique() {
    for (i, a) in VIPER_EDGES.iter().enumerate() {
        for (j, b) in VIPER_EDGES.iter().enumerate().skip(i + 1) {
            let same = (a.from == b.from && a.to == b.to) || (a.from == b.to && a.to == b.from);
            assert!(!same, "edges {} and {} share the endpoint pair", i, j);
        }
    }
}
