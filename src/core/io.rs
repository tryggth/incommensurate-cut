use std::fs::{self, File};
use std::io::BufWriter;

use serde::Serialize;

/// RFC-4180 compliant CSV field escaping: quotes any string containing `,`, `"`, `\n`, or `\r`.
pub fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// Write wall-clock timing telemetry separately into `logs/timings/<binary_name>.json`
/// so scientific outputs in `results/*.json` remain 100% deterministic across runs.
pub fn write_timing_json<T: Serialize>(binary_name: &str, payload: &T) {
    fs::create_dir_all("logs/timings").expect("Failed to create logs/timings/");
    let path = format!("logs/timings/{binary_name}.json");
    let f = File::create(&path).unwrap_or_else(|e| panic!("Failed to create {path}: {e}"));
    serde_json::to_writer_pretty(BufWriter::new(f), payload)
        .unwrap_or_else(|e| panic!("Failed to serialize {path}: {e}"));
}

/// Format an `Option<f64>` with fixed precision, or empty string if `None`/non-finite.
pub fn fmt_opt_f64(val: Option<f64>, prec: usize) -> String {
    match val {
        Some(v) if v.is_finite() => format!("{v:.prec$}"),
        _ => String::new(),
    }
}

/// Format an `Option<f64>` in scientific notation, or empty string if `None`/non-finite.
pub fn fmt_opt_sci(val: Option<f64>) -> String {
    match val {
        Some(v) if v.is_finite() => format!("{v:.3e}"),
        _ => String::new(),
    }
}
