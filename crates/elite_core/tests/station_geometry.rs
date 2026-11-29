//! Coriolis station geometry invariants, checked against the reference tables.
//!
//! Data comes from `library/common/main/variable/ship_coriolis.asm`; these
//! tests pin the exact numbers, the structural rules the 6502 renderer relies
//! on, and the deterministic projection scenes against an independent fixture.

use elite_core::ships::{
    project_shape, project_ship, scene_pose, viper, CullReason, ProjectedShape, ShipVertex,
};
use elite_core::station::{
    coriolis, CORIOLIS_EDGES, CORIOLIS_FACES, CORIOLIS_NORMAL_SCALE, CORIOLIS_VERTICES,
    STATION_AREA, STATION_EDGE_COUNT, STATION_ENERGY, STATION_FACE_COUNT, STATION_SPEED,
    STATION_VERTEX_COUNT, STATION_VISIBILITY,
};

// [1] Table sizes, blueprint slices and the station constants.
#[test]
fn station_has_reference_sizes_and_constants() {
    let station = coriolis();
    assert_eq!(station.vertices.len(), 16);
    assert_eq!(station.edges.len(), 28);
    assert_eq!(station.faces.len(), 14);

    assert_eq!(STATION_VERTEX_COUNT, 16);
    assert_eq!(STATION_EDGE_COUNT, 28);
    assert_eq!(STATION_FACE_COUNT, 14);

    assert_eq!(station.vertices.len(), CORIOLIS_VERTICES.len());
    assert_eq!(station.edges.len(), CORIOLIS_EDGES.len());
    assert_eq!(station.faces.len(), CORIOLIS_FACES.len());

    assert_eq!(CORIOLIS_NORMAL_SCALE, 1);
    assert_eq!(station.normal_scale, 1);

    assert_eq!(STATION_VISIBILITY, 120);
    assert_eq!(STATION_ENERGY, 240);
    assert_eq!(STATION_AREA, 25600);
    assert_eq!(STATION_SPEED, 0);
}

// [2] Anchor vertices: a hull corner and the two slot diagonals.
#[test]
fn vertex_anchors_match_reference() {
    let anchors = [
        (0usize, (160, 0, 160, [0, 1, 2, 6], 31)),
        (12usize, (10, -30, 160, [0, 0, 0, 0], 30)),
        (15usize, (-10, -30, 160, [0, 0, 0, 0], 30)),
    ];
    for (index, expected) in anchors {
        let vertex = CORIOLIS_VERTICES[index];
        let got = (
            vertex.x,
            vertex.y,
            vertex.z,
            vertex.faces,
            vertex.visibility,
        );
        assert_eq!(got, expected, "vertex {}", index);
    }
}

// [3] Anchor face normals: front, left and rear.
#[test]
fn face_normal_anchors_match_reference() {
    let anchors = [
        (0usize, (0, 0, 160, 31)),
        (5usize, (0, -160, 0, 31)),
        (13usize, (0, 0, -160, 31)),
    ];
    for (index, expected) in anchors {
        let face = CORIOLIS_FACES[index];
        let got = (face.normal_x, face.normal_y, face.normal_z, face.visibility);
        assert_eq!(got, expected, "face {}", index);
    }
}

// [4] All stored indices are in range: endpoints < 16, face slots < 14.
#[test]
fn indices_are_in_range() {
    for (index, edge) in CORIOLIS_EDGES.iter().enumerate() {
        assert!(edge.from < 16, "edge {} starts out of range", index);
        assert!(edge.to < 16, "edge {} ends out of range", index);
        for slot in edge.faces {
            assert!(slot < 14, "edge {} references face {}", index, slot);
        }
    }
    for (index, vertex) in CORIOLIS_VERTICES.iter().enumerate() {
        for slot in vertex.faces {
            assert!(slot < 14, "vertex {} references face {}", index, slot);
        }
    }
}

// [5] Every vertex is an endpoint of at least one edge.
#[test]
fn every_vertex_is_used_by_an_edge() {
    for vertex in 0u8..16 {
        let used = CORIOLIS_EDGES
            .iter()
            .any(|edge| edge.from == vertex || edge.to == vertex);
        assert!(used, "vertex {} is not used by any edge", vertex);
    }
}

// [6] No two edges connect the same unordered pair of vertices.
#[test]
fn edge_endpoint_pairs_are_unique() {
    for (i, a) in CORIOLIS_EDGES.iter().enumerate() {
        for (j, b) in CORIOLIS_EDGES.iter().enumerate().skip(i + 1) {
            let same = (a.from == b.from && a.to == b.to) || (a.from == b.to && a.to == b.from);
            assert!(!same, "edges {} and {} share the endpoint pair", i, j);
        }
    }
}

// Integer centroid of every vertex that lists `face` among its face slots.
fn face_centroid_i64(vertices: &[ShipVertex], face: usize) -> ((i64, i64, i64), i64) {
    let mut sum_x: i64 = 0;
    let mut sum_y: i64 = 0;
    let mut sum_z: i64 = 0;
    let mut count: i64 = 0;
    for vertex in vertices {
        if vertex
            .faces
            .iter()
            .any(|referenced| usize::from(*referenced) == face)
        {
            sum_x += i64::from(vertex.x);
            sum_y += i64::from(vertex.y);
            sum_z += i64::from(vertex.z);
            count += 1;
        }
    }
    assert!(count > 0, "face {} is not referenced by any vertex", face);
    ((sum_x / count, sum_y / count, sum_z / count), count)
}

// [7] Each face normal points away from the station: dot(normal, centroid) > 0.
#[test]
fn face_normals_point_outward() {
    for (index, face) in CORIOLIS_FACES.iter().enumerate() {
        let (centroid, count) = face_centroid_i64(&CORIOLIS_VERTICES, index);
        let dot = i64::from(face.normal_x) * centroid.0
            + i64::from(face.normal_y) * centroid.1
            + i64::from(face.normal_z) * centroid.2;
        assert!(
            dot > 0,
            "face {} has non-positive dot {} (centroid {:?}, {} vertices)",
            index,
            dot,
            centroid,
            count
        );
    }

    // The docking-slot vertices (12..15) belong to face 0, so its centroid is
    // pulled towards the slot and still keeps the outward dot positive.
    let (_, count) = face_centroid_i64(&CORIOLIS_VERTICES, 0);
    assert_eq!(count, 8, "face 0 must include the four slot vertices");
}

// The expected projection values come from an independent integer model
// (docs/tasks/T09_gen_station.py), never from the code under test.
// The fixture is generated byte-for-byte; keep rustfmt away from it.
#[rustfmt::skip]
#[path = "data/coriolis_projection_expected.rs"]
mod expected;

// [8] Every deterministic scene matches the independent fixture exactly.
#[test]
fn scenes_match_independent_fixture() {
    let station = coriolis();
    for scene in expected::CORIOLIS_SCENES {
        let pose = scene_pose(scene.name).unwrap_or_else(|| panic!("scene {}", scene.name));
        let projection = project_shape(&station, &pose);
        assert_eq!(projection.cull.is_none(), scene.visible, "{}", scene.name);
        let cull_text = match projection.cull {
            None => "visible",
            Some(CullReason::Behind) => "behind",
            Some(CullReason::Far) => "far",
            Some(CullReason::OutsideFovX) => "outside_fov_x",
            Some(CullReason::OutsideFovY) => "outside_fov_y",
        };
        assert_eq!(cull_text, scene.cull, "{}", scene.name);
        assert_eq!(
            projection.faces.as_slice(),
            scene.faces.as_slice(),
            "{}",
            scene.name
        );
        assert_eq!(
            projection.vertices.as_slice(),
            scene.vertices.as_slice(),
            "{}",
            scene.name
        );
        let edges: Vec<(u8, i32, i32, i32, i32)> = projection
            .edges
            .iter()
            .map(|(index, (x1, y1), (x2, y2))| (*index, *x1, *y1, *x2, *y2))
            .collect();
        assert_eq!(edges.as_slice(), scene.edges, "{}", scene.name);
    }
}

// [9] Viper regression: the fixed-size wrapper stays identical to the generic
// projection and keeps its 7-face / 15-vertex shape.
#[test]
fn viper_projection_matches_generic_shape() {
    let ship = viper();
    for name in elite_core::ships::SCENE_NAMES {
        let pose = scene_pose(name).unwrap_or_else(|| panic!("scene {}", name));
        let fixed = project_ship(&ship, &pose);
        let generic: ProjectedShape = project_shape(&ship, &pose);
        assert_eq!(fixed.cull, generic.cull, "{}", name);
        assert_eq!(fixed.faces.len(), 7, "{}", name);
        assert_eq!(fixed.vertices.len(), 15, "{}", name);
        assert_eq!(fixed.faces.as_slice(), generic.faces.as_slice(), "{}", name);
        assert_eq!(
            fixed.vertices.as_slice(),
            generic.vertices.as_slice(),
            "{}",
            name
        );
        assert_eq!(fixed.edges, generic.edges, "{}", name);
    }
}
