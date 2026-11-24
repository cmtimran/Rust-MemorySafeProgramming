//! File I/O and data persistence module.
//!
//! Demonstrates **Technique: Safe File I/O & Persistence** with atomic error mapping,
//! using `TryFrom` to parse records from disk and `Exportable` to write them.

use crate::errors::GradeError;
use crate::models::StudentRecord;
use crate::traits::Exportable;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

/// Saves a collection of `StudentRecord`s to a CSV formatted file.
///
/// # Errors
/// Returns `GradeError::IoError` if file creation or writing fails.
pub fn save_to_csv<P: AsRef<Path>>(path: P, students: &[StudentRecord]) -> Result<(), GradeError> {
    let mut file = File::create(path).map_err(|e| GradeError::IoError(e.to_string()))?;

    // Write header line
    writeln!(file, "Name,Score").map_err(|e| GradeError::IoError(e.to_string()))?;

    // Write records using Exportable trait
    for s in students {
        writeln!(file, "{}", s.to_csv_record()).map_err(|e| GradeError::IoError(e.to_string()))?;
    }

    file.flush().map_err(|e| GradeError::IoError(e.to_string()))?;
    Ok(())
}

/// Loads a collection of `StudentRecord`s from a CSV formatted file.
///
/// # Errors
/// Returns `GradeError::IoError` if file cannot be opened, or `GradeError::InvalidFormat`
/// if any line does not conform to valid student record data.
pub fn load_from_csv<P: AsRef<Path>>(path: P) -> Result<Vec<StudentRecord>, GradeError> {
    let file = File::open(path).map_err(|e| GradeError::IoError(e.to_string()))?;
    let reader = BufReader::new(file);
    let mut students = Vec::new();

    for (line_idx, line_res) in reader.lines().enumerate() {
        let line = line_res.map_err(|e| GradeError::IoError(e.to_string()))?;
        let trimmed = line.trim();

        // Skip blank lines or CSV header row
        if trimmed.is_empty() || (line_idx == 0 && trimmed.eq_ignore_ascii_case("name,score")) {
            continue;
        }

        let student = StudentRecord::try_from(trimmed)?;
        students.push(student);
    }

    Ok(students)
}

/// Reveals the given file path in Windows File Explorer or opens its parent directory.
pub fn reveal_in_explorer<P: AsRef<Path>>(path: P) {
    #[cfg(target_os = "windows")]
    {
        let p = path.as_ref();
        let abs_path = std::fs::canonicalize(p).unwrap_or_else(|_| {
            if let Ok(cur) = std::env::current_dir() {
                cur.join(p)
            } else {
                p.to_path_buf()
            }
        });

        let _ = std::process::Command::new("explorer.exe")
            .arg(format!("/select,{}", abs_path.display()))
            .spawn();
    }
}
