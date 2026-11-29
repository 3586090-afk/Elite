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

// The expected projection values come from an independent integer model
// (docs/tasks/T06_gen_projection.py), never from the code under test.
// The fixture is generated byte-for-byte; keep rustfmt away from it.
#[rustfmt::skip]
#[path = "data/viper_projection_expected.rs"]
mod expected;

use elite_core::ships::{
    normalise_point, project_ship, scene_pose, tdiv, CullReason, IDENTITY, PITCH_MINUS_45, ROLL_90,
    SCENE_NAMES, YAW_180, YAW_45,
};

// [6] Integer division truncates to zero; normalisation shifts and clamps depth.
#[test]
fn tdiv_and_normalise_point_match_reference() {
    assert_eq!(tdiv(7, 2), 3);
    assert_eq!(tdiv(-7, 2), -3);
    assert_eq!(tdiv(7, -2), -3);
    assert_eq!(tdiv(-7, -2), 3);
    assert_eq!(tdiv(0, 5), 0);

    assert_eq!(normalise_point([0, 0, 4]), [0, 0, 4]);
    assert_eq!(normalise_point([0, 0, 3]), [0, 0, 4]);
    assert_eq!(normalise_point([0, 0, -500]), [0, 0, 4]);
    assert_eq!(normalise_point([256, -256, 1]), [128, -128, 4]);
    assert_eq!(normalise_point([0, 16, -476]), [0, 8, 4]);
    assert_eq!(normalise_point([0, 0, 49152]), [0, 0, 192]);
}

// [7] Every deterministic scene matches the independent fixture exactly.
#[test]
fn scenes_match_independent_fixture() {
    let ship = viper();
    for scene in expected::VIPER_SCENES {
        let pose = scene_pose(scene.name).unwrap_or_else(|| panic!("scene {}", scene.name));
        let projection = project_ship(&ship, &pose);
        assert_eq!(projection.cull.is_none(), scene.visible, "{}", scene.name);
        let cull_text = match projection.cull {
            None => "visible",
            Some(CullReason::Behind) => "behind",
            Some(CullReason::Far) => "far",
            Some(CullReason::OutsideFovX) => "outside_fov_x",
            Some(CullReason::OutsideFovY) => "outside_fov_y",
        };
        assert_eq!(cull_text, scene.cull, "{}", scene.name);
        assert_eq!(projection.faces, scene.faces, "{}", scene.name);
        assert_eq!(projection.vertices, scene.vertices, "{}", scene.name);
        let edges: Vec<(u8, i32, i32, i32, i32)> = projection
            .edges
            .iter()
            .map(|(index, (x1, y1), (x2, y2))| (*index, *x1, *y1, *x2, *y2))
            .collect();
        assert_eq!(edges.as_slice(), scene.edges, "{}", scene.name);
    }
}

// [8] Boundary scenes: exactly the expected faces and cull reasons.
#[test]
fn scene_boundaries_are_exact() {
    let ship = viper();
    let front = project_ship(&ship, &scene_pose("front").expect("front scene"));
    assert_eq!(front.cull, None);
    assert_eq!(front.faces, [false, true, true, true, true, false, false]);

    let rear = project_ship(&ship, &scene_pose("rear").expect("rear scene"));
    assert_eq!(rear.cull, None);
    assert_eq!(rear.faces, [false, false, false, false, false, false, true]);

    for (name, reason) in [
        ("outside_fov_x", CullReason::OutsideFovX),
        ("far", CullReason::Far),
        ("behind", CullReason::Behind),
    ] {
        let projection = project_ship(&ship, &scene_pose(name).expect(name));
        assert_eq!(projection.cull, Some(reason), "{}", name);
        assert_eq!(projection.faces, [false; 7], "{}", name);
        assert!(projection.edges.is_empty(), "{}", name);
    }
}

// [9] Edges 14..19 belong to face 6 only, so they follow face 6 visibility.
#[test]
fn back_face_edges_follow_face_six() {
    let ship = viper();
    for (index, edge) in VIPER_EDGES.iter().enumerate().skip(14) {
        assert_eq!(edge.faces, [6, 6], "edge {}", index);
    }

    let rear = project_ship(&ship, &scene_pose("rear").expect("rear scene"));
    let front = project_ship(&ship, &scene_pose("front").expect("front scene"));
    assert!(rear.faces[6]);
    assert!(!front.faces[6]);

    for index in 14u8..20 {
        assert_eq!(
            rear.edges.iter().any(|(edge, _, _)| *edge == index),
            rear.faces[6],
            "rear edge {}",
            index
        );
        assert_eq!(
            front.edges.iter().any(|(edge, _, _)| *edge == index),
            front.faces[6],
            "front edge {}",
            index
        );
    }
}

// [10] Orientation matrices are the exact fixed-point constants of §4.1.
#[test]
fn orientation_matrices_match_reference() {
    assert_eq!(IDENTITY, [[256, 0, 0], [0, 256, 0], [0, 0, 256]]);
    assert_eq!(YAW_180, [[-256, 0, 0], [0, 256, 0], [0, 0, -256]]);
    assert_eq!(YAW_45, [[181, 0, 181], [0, 256, 0], [-181, 0, 181]]);
    assert_eq!(PITCH_MINUS_45, [[256, 0, 0], [0, 181, 181], [0, -181, 181]]);
    assert_eq!(ROLL_90, [[0, -256, 0], [256, 0, 0], [0, 0, 256]]);
}

// [11] Scene names cover the fixture in order; unknown names are rejected.
#[test]
fn scene_names_cover_the_fixture() {
    assert_eq!(SCENE_NAMES.len(), expected::VIPER_SCENES.len());
    for (index, scene) in expected::VIPER_SCENES.iter().enumerate() {
        assert_eq!(SCENE_NAMES[index], scene.name);
        assert!(scene_pose(scene.name).is_some(), "{}", scene.name);
    }
    assert!(scene_pose("not_a_scene").is_none());
}
