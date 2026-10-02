# Student Grade Tracker (Simple & Easy Rust Assignment 1)

**Course**: [Rust: memory safe programming]  
**Assignment**: Assignment 1 (Console Implementation)

---

## 📌 Project Overview
This is a **compact, single-file, easy-to-understand console application** designed specifically for Assignment 1.

It manages student records (`Name, Score`), parses string inputs safely, calculates letter grades, computes class statistics, and processes a review queue sequentially.

---

## 🎯 Techniques Included from Course Syllabus

The assignment requires at least **2** techniques. This project cleanly demonstrates **6 distinct techniques** in a single file ([`src/main.rs`](src/main.rs)):

1. **`Error Handling`** (`Lines 8-32`):
   - Custom `enum GradeError` with variants: `InvalidFormat(String)`, `InvalidScore(u32)`, and `EmptyList`.
   - Implements `std::fmt::Display` and `std::error::Error`.

2. **`Declarative Macros (macro_rules!)`** (`Lines 43-53`):
   - A clean domain macro: `student!("Grace", 88)` for convenient struct initialization.

3. **`TryFrom` and `TryInto` Traits** (`Lines 59-85`):
   - `TryFrom<&str> for StudentRecord`: Safely parses raw strings like `"Alice, 85"`. Returns meaningful errors for invalid score or format.
   - Blanket standard library `TryInto`: Automatically converts strings via `.try_into()`.

4. **`Custom Trait Implementation`** (`Lines 90-112`):
   - `trait GradeReport` defining `letter_grade(&self)` and `summary(&self)`.
   - Pattern matching against score ranges (`90..=100 => "A"`, etc.).

5. **`Higher Order Functions (HOF) & Closures`** (`Lines 117-133`):
   - `filter_students<F>(...)` accepting generic closure predicates `F: Fn(&StudentRecord) -> bool`.
   - Accumulator closure with `.fold(0, |acc, s| acc + s.score)` for computing class averages.
   - `.max_by_key(|s| s.score)` iterator combinator to find top performers.

6. **`Pattern Matching & Control Flow (while let & if let)`** (`Lines 226-241`):
   - Sequential review queue processing using `while let Some(student) = review_queue.pop()`.
   - Conditional evaluation using `if let "A" = student.letter_grade()`.

---

## 🚀 How to Run

### Run the program:
```bash
cargo run
```

### Run all 9 unit tests:
```bash
cargo test
```
*(All 9 unit tests pass automatically)*
