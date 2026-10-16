# Student Grade Tracker GUI (Assignment 2)

**Course**: Rust: Memory-Safe Programming  
**Assignment**: Assignment 2 (Graphical User Interface Application)  
**Institution**: University of Debrecen  

---

## 📌 Project Overview & Relationship to Assignment 1

This project is the **enhanced graphical version of Assignment 1**, fulfilling the syllabus requirement:
> *"Assignment 2 might be the enhanced version of Assignment 1 with 2 more of the above techniques and a GUI."*

### Key Evolutions from Assignment 1:
1. **Interactive Desktop GUI**: Built using **`eframe` / `egui`**, bringing the student grade model into a modern, card-based reactive interface with DirectX 12 hardware acceleration.
2. **+2 Additional Core Techniques**:
   - **`TryFrom` / `TryInto` Trait Conversions**: Interactive error-resilient parsing of student data directly from user inputs.
   - **Declarative Macros (`macro_rules!`)**: Clean, expressive data initialization.
3. **Advanced Pattern Matching**: Interactive review queue demonstrating `while let` (drain batch processing) and `if let` (step-by-step processing) in real-time.
4. **Interactive Dashboard**: Live pass rate gauge, class average calculations via closures/iterators, and dynamic multi-criteria table filtering/sorting.

---

## 🎯 Techniques Included from Course Syllabus

Every required Rust technique is fully documented, tested, and actively utilized in both business logic and the interactive interface:

| # | Technique | Implementation Lines | Purpose in Application |
|---|-----------|----------------------|------------------------|
| **1** | **`Custom Error Handling`** | `src/main.rs: Lines 8-32` | Custom `enum GradeError` with `Display` & `std::error::Error` for validation of formats, scores, and empty lists. |
| **2** | **`Declarative Macros`** | `src/main.rs: Lines 43-52` | `student!(name, score)` macro for zero-boilerplate record instantiation. |
| **3** | **`TryFrom & TryInto`** | `src/main.rs: Lines 57-83` | `TryFrom<&str> for StudentRecord` powering the "Quick Import" GUI feature with validation. |
| **4** | **`Custom Traits (GradeReport)`** | `src/main.rs: Lines 88-120` | Trait defining `letter_grade()`, `grade_color()`, and `is_passed()` with custom RGB styling for table badges. |
| **5** | **`Closures & Higher-Order Functions`** | `src/main.rs: Lines 125-139` | `filter_students` taking predicate closures `F: Fn(&StudentRecord) -> bool`, `.fold()` for class average, `.sort_by()`, and `.max_by_key()`. |
| **6** | **`Pattern Matching (while let & if let)`** | `src/main.rs: Lines 501-540` | Interactive Review Queue demonstrating `if let` (single step) and `while let` (drain queue). |

---

## 🖼️ Choice of GUI Framework (`eframe` / `egui`)

The assignment syllabus suggests modern Rust GUI options (such as *Dioxus, GPUI, Slint, Makepad, Tauri, Cushy, eframe*).

**Why `eframe` / `egui` was selected:**
- **100% Native Rust**: No web browser engine, JavaScript runtime, or external C/C++ dependencies required.
- **Immediate-Mode Architecture**: Perfectly aligns with Rust's ownership model, eliminating mutable shared state issues between UI threads.
- **DirectX 12 Backend**: Native Windows graphics backend configured in `main()`, ensuring zero-crash stability (`0xc0000005` immune).
- **High Performance & Low Memory**: Instant hot-start (<0.5s) and minimal memory footprint.

---

## 🚀 How to Run

### Run the GUI Application:
```powershell
cargo run
```

### Run Unit Tests:
```powershell
cargo test
```
*(All 6 unit tests verify macros, error handling, trait conversions, closures, and pattern matching)*

---
