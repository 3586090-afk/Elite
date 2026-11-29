//! T04: неинтерактивный сценарий и отчёт T01 как CLI-поверхность.

use std::process::Command;

use elite_app::demo::run_demo;
use elite_app::report::core_report;

#[test]
fn demo_runs_all_transitions_and_reports_ok() {
    let mut output = Vec::new();
    let ok = run_demo(&mut output).expect("demo writes into memory");
    let text = String::from_utf8(output).expect("demo output is UTF-8");

    assert!(ok, "demo reported a mismatch:\n{text}");
    assert!(text.contains("T04 demo"));
    assert!(text.contains("Lave (system 7)"));
    assert!(text.contains("Food"));
    assert!(text.contains("Куплено 2 t Food"));
    assert!(text.contains("Прыжок Lave (system 7) -> system 55: 3.6 ly"));
    assert!(text.contains("Куплено"));
    assert!(text.contains("Сохранено"));
    assert!(text.contains("Загружено"));
    assert!(text.contains("STATUS: t04-demo-ok"));
    assert!(!text.contains("STATUS: t04-demo-failed"));
}

#[test]
fn core_report_keeps_t01_anchors() {
    let report = core_report();
    assert!(report.contains("Lave: system 7"));
    assert!(report.contains("coordinates: (20, 173)"));
    assert!(report.contains("economy: 5"));
    assert!(report.contains("government: 3"));
    assert!(report.contains("productivity: 7000"));
    assert!(report.contains("STATUS: core-online"));
}

// [13] 7 p.13: `elite_app --scene front` prints the scene report and exits 0.
#[test]
fn scene_flag_prints_the_front_report() {
    let result = Command::new(env!("CARGO_BIN_EXE_elite_app"))
        .args(["--scene", "front"])
        .output()
        .expect("elite_app runs with --scene front");
    let stdout = String::from_utf8(result.stdout).expect("report output is UTF-8");
    let stderr = String::from_utf8(result.stderr).unwrap_or_default();

    assert!(
        result.status.success(),
        "exit status {:?}\nstderr: {}",
        result.status,
        stderr
    );
    assert!(stdout.contains("faces 1,2,3,4"), "stdout: {stdout}");
    assert!(stdout.contains("edges 12/20"), "stdout: {stdout}");
}
