//! T04: неинтерактивный сценарий и отчёт T01 как CLI-поверхность.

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
