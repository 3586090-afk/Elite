//! T06: wireframe layer on top of `elite_core::ships`.
//!
//! The projection math stays in the kernel (`project_ship`, §4); this module only
//! turns one `ShipProjection` into drawable screen segments and turns one
//! deterministic scene into the one-line report `elite_app --scene <name>` prints.
//! Everything below stays integer: screen coordinates are `(i32, i32)` pairs of
//! the 256x192 projection frame (see DEVIATION T06-3, they may leave the frame).

use elite_core::{ships, station};

/// One screen segment: the endpoints of a visible edge.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Line {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
}

/// Wireframe of one ship: whether the ship passes the whole-ship cull test,
/// which faces point towards the viewer and the visible segments in table order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Wireframe {
    pub visible: bool,
    pub faces: [bool; 7],
    pub lines: Vec<Line>,
}

/// Project one ship and convert the result into screen segments.
#[must_use]
pub fn render_ship(shape: &ships::ShipBlueprint, pose: &ships::ShipPose) -> Wireframe {
    let projection = ships::project_ship(shape, pose);
    Wireframe {
        visible: projection.cull.is_none(),
        faces: projection.faces,
        lines: projection
            .edges
            .into_iter()
            .map(|(_, (x1, y1), (x2, y2))| Line { x1, y1, x2, y2 })
            .collect(),
    }
}

/// Wireframe of one deterministic scene, or `None` for an unknown name.
#[must_use]
pub fn render_scene(name: &str) -> Option<Wireframe> {
    let pose = ships::scene_pose(name)?;
    Some(render_ship(&ships::viper(), &pose))
}

/// Label of one whole-ship cull reason, as the report prints it.
#[must_use]
fn cull_label(reason: ships::CullReason) -> &'static str {
    match reason {
        ships::CullReason::Behind => "behind",
        ships::CullReason::Far => "far",
        ships::CullReason::OutsideFovX => "outside_fov_x",
        ships::CullReason::OutsideFovY => "outside_fov_y",
    }
}

/// One-line report of a deterministic scene:
/// `scene <name>: visible|hidden(<reason>), faces <indices|none>, edges <N>/20`.
/// `None` for an unknown scene name.
#[must_use]
pub fn scene_report(name: &str) -> Option<String> {
    let pose = ships::scene_pose(name)?;
    let projection = ships::project_ship(&ships::viper(), &pose);

    let visibility = match projection.cull {
        None => "visible".to_string(),
        Some(reason) => format!("hidden({})", cull_label(reason)),
    };

    let face_labels: Vec<String> = (0..projection.faces.len())
        .filter(|index| projection.faces[*index])
        .map(|index| index.to_string())
        .collect();
    let faces = if face_labels.is_empty() {
        "none".to_string()
    } else {
        face_labels.join(",")
    };

    Some(format!(
        "scene {}: {}, faces {}, edges {}/{}",
        name,
        visibility,
        faces,
        projection.edges.len(),
        ships::VIPER_EDGES.len(),
    ))
}

/// One-line report of the Coriolis station in a deterministic scene:
/// `station <name>: visible|hidden(<reason>), faces <indices|none>, edges <N>/28`.
/// `None` for an unknown scene name.
#[must_use]
pub fn station_report(name: &str) -> Option<String> {
    let pose = ships::scene_pose(name)?;
    let projection = ships::project_shape(&station::coriolis(), &pose);

    let visibility = match projection.cull {
        None => "visible".to_string(),
        Some(reason) => format!("hidden({})", cull_label(reason)),
    };

    let face_labels: Vec<String> = (0..projection.faces.len())
        .filter(|index| projection.faces[*index])
        .map(|index| index.to_string())
        .collect();
    let faces = if face_labels.is_empty() {
        "none".to_string()
    } else {
        face_labels.join(",")
    };

    Some(format!(
        "station {}: {}, faces {}, edges {}/{}",
        name,
        visibility,
        faces,
        projection.edges.len(),
        station::CORIOLIS_EDGES.len(),
    ))
}

/// Reports of the Coriolis station in every deterministic scene, in
/// `ships::SCENE_NAMES` order, plus the T09-A status line.
#[must_use]
pub fn station_lines() -> Vec<String> {
    let mut lines: Vec<String> = ships::SCENE_NAMES
        .iter()
        .filter_map(|name| station_report(name))
        .collect();
    assert_eq!(
        lines.len(),
        ships::SCENE_NAMES.len(),
        "every scene name must have a station report"
    );
    lines.push("STATUS: t09-station-ok".to_string());
    lines
}
