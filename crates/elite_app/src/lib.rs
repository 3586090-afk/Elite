//! Консольный вертикальный срез Elite (T04).
//!
//! На реальных данных T01–T03: стартовый `Commander::jameson()` в Lave,
//! рынок из [`elite_core::market`], расстояния и топливо по `TT111`/`hyp`,
//! прыжок с пересозданием рынка и сохранение в собственный формат `ELRS`.
//!
//! Разбор команд и переходы отделены от ввода-вывода, поэтому сценарии
//! проверяются тестами через [`commands::parse`]/[`commands::execute`], а не
//! через stdin.

pub mod commands;
pub mod demo;
pub mod dock_demo;
pub mod dock_test;
pub mod flight_demo;
pub mod game;
pub mod nav;
pub mod render;
pub mod report;
pub mod sound;
pub mod voice;

pub use commands::{execute, help_text, parse, Command, CommandError, CommandOutcome};
pub use demo::run_demo;
pub use game::{
    credits_text, galaxy, system_label, DockError, Game, GameError, JumpError, JumpOutcome,
    ReachableSystem, SaveFileError, SystemInfo, LAVE_SYSTEM, SYSTEM_COUNT,
};
pub use nav::{distance_units, light_years_text, system_position, MAX_RANGE_UNITS};
pub use render::{render_scene, render_ship, scene_report, Line, Wireframe};
pub use report::core_report;
