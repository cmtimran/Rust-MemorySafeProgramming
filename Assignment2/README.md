# Student Grade Tracker GUI (Assignment 2)

**Course**: [Rust: memory safe programming]  
**Assignment**: Assignment 2 (Graphical User Interface Application)

---

## 📌 Project Overview
This is a modern, high-performance desktop GUI application built in **Rust** using **`eframe` / `egui`**, extending the domain model from Assignment 1 with interactive capabilities.

It allows teachers and students to interactively manage academic records, import entries via custom traits, filter passing and failing students using closures, review students sequentially using pattern matching, and view live class analytics and grade distributions.

---

## 🎯 Techniques Included from Course Syllabus

This project demonstrates the required core Rust language concepts in a real-world graphical context:

1. **`Custom Error Handling`** (`Lines 8-32`):
   - `enum GradeError` with `InvalidFormat(String)`, `InvalidScore(u32)`, and `EmptyList`.
   - Implements `std::fmt::Display` and `std::error::Error`.
   - Used for interactive validation in GUI text fields and imports.

2. **`Declarative Macros (macro_rules!)`** (`Lines 43-53`):
   - `student!("Alice Johnson", 94)` used to generate sample datasets cleanly.

3. **`TryFrom & TryInto` Trait Conversions** (`Lines 58-85`):
   - `TryFrom<&str> for StudentRecord`: Powers the "Quick Import" GUI feature, parsing raw `"Name, Score"` lines with error reporting.

4. **`Custom Trait Implementation (GradeReport)`** (`Lines 90-128`):
   - Defines `letter_grade(&self)`, `grade_color(&self)`, and `is_passed(&self)`.
   - Implemented for `StudentRecord`, dynamically styling table rows and letter grade badges (`A`, `B`, `C`, `D`, `E`, `F`).

5. **`Closures & Higher-Order Functions (HOF)`** (`Lines 133-148`):
   - Generic higher-order function `filter_students` taking predicate closures `F: Fn(&StudentRecord) -> bool`.
   - `.fold(0, |acc, s| acc + s.score)` for computing class average score.
   - Dynamic UI list filtering (`.filter(...)`) and sorting (`.sort_by(...)`) with closures.
   - Finding top and lowest performers with `.max_by_key(...)` and `.min_by_key(...)`.

6. **`Pattern Matching & Control Flow (while let & if let)`** (`Lines 237-268`):
   - **Interactive Review Queue**:
     - `if let Some(student) = self.review_queue.pop()` for step-by-step sequential evaluation.
     - `while let Some(student) = self.review_queue.pop()` for draining and batch processing the queue.

---

## 🚀 How to Run

### Run the GUI Application:
```bash
cargo run
```

### Run Unit Tests:
```bash
cargo test
```
*(All 6 unit tests pass)*
