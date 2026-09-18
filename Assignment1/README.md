# Student Grade Tracker (Simple & Easy Rust Assignment 1)

**Course**: [Rust: memory safe programming (INMPA9935-21/26f)](https://elearning.unideb.hu/course/view.php?id=13248)  
**Assignment**: Assignment 1 (Console-only implementation)

---

## 📌 Project Overview
This is a **compact, single-file, easy-to-understand console application** designed specifically for Assignment 1.

It manages student records (`Name, Score`), parses string inputs safely, calculates passing/failing status, computes class averages, and processes a review queue.

---

## 🎯 Techniques Included from Course Syllabus

The assignment requires at least **2** techniques. This project cleanly demonstrates **5 techniques** in a single file ([`src/main.rs`](src/main.rs)):

1. **`Error handling`** (`Line 9-31`):
   - Custom `enum GradeError` with variants: `InvalidFormat`, `InvalidScore`, and `EmptyList`.
   - Implements `std::fmt::Display` and `std::error::Error`.
   
2. **`TryFrom` and `TryInto`** (`Line 54-80`):
   - `TryFrom<&str> for StudentRecord`: Safely parses raw strings like `"Alice, 85"`. Fails if score > 100 or format is wrong.
   - Blanket `TryInto`: Automatically available via `let student: Result<StudentRecord, GradeError> = "Frank, 74".try_into();`.

3. **`Closures`** (`Line 126-146`):
   - Filter predicate closure: `|s| s.score >= 50` (to filter passing students).
   - Filter predicate closure: `|s| s.score < 50` (to filter failing students).
   - Accumulator closure: `|acc, s| acc + s.score` (for average score calculation).

4. **`Higher Order Functions`** (`Line 86-102`):
   - `filter_students<F>(students: &[StudentRecord], predicate: F)`: A function accepting a closure.
   - `.fold(...)` and `.filter(...)` iterator methods.

5. **`while let`** (`Line 158-163`):
   - Draining a review queue:
     ```rust
     while let Some(student) = review_queue.pop() {
         // Process each student
     }
     ```

6. **Bonus: `macro_rules!`** (`Line 42-50`):
   - A simple, clean macro: `student!("Grace", 88)`.

---

## 🚀 How to Run

### Run the program:
```bash
cargo run
```

### Run tests:
```bash
cargo test
```
*(All 5 unit tests pass)*
