#![no_main]

//! Fuzzing del parser `scl_subset_v1` y del motor de análisis.
//!
//! Invariantes: sin pánico; rangos dentro de la fuente y sobre fronteras UTF-8;
//! un análisis interrumpido nunca se presenta como completo.

use libfuzzer_sys::fuzz_target;
use opentia_mcp::engine::Engine;
use opentia_mcp::scl::{scan, ScanResult};
use serde_json::json;

fn check(src: &str, r: &ScanResult) {
    let len = src.len();
    for d in &r.declarations {
        let s = &d.source_range;
        assert!(s.start <= s.end && s.end <= len);
        assert!(src.is_char_boundary(s.start) && src.is_char_boundary(s.end));
    }
    for x in &r.references {
        let s = &x.source_range;
        assert!(s.start <= s.end && s.end <= len);
        assert!(src.is_char_boundary(s.start) && src.is_char_boundary(s.end));
    }
    for d in &r.diagnostics {
        if let Some(range) = &d.range {
            assert!(range.start <= range.end && range.end <= len);
            assert!(src.is_char_boundary(range.start) && src.is_char_boundary(range.end));
        }
    }
    if r.limit.is_some() {
        assert!(!r.complete && !r.scan_complete);
    }
}

fuzz_target!(|data: &[u8]| {
    let Ok(src) = std::str::from_utf8(data) else {
        return;
    };
    let r = scan(src);
    check(src, &r);

    // El camino completo de la herramienta también debe ser seguro.
    let engine = Engine::new();
    let args = json!({ "source": src, "profile": "scl_subset_v1" });
    let _ = engine.run("validate_scl", Some(&args));
    let _ = engine.run("analyze_program", Some(&args));
});
