# NEXUS Practice Program Collection

**25 standalone `.nxs` programs** designed for the implemented NEXUS language.

These are practice/acceptance programs, not language features beyond the current implementation. NEXUS does not yet support user-defined functions, arrays, input, or user-defined types. Each file is an independent program.

## Programs

01. **Student Result Report** — `01_student_result_report.nxs`
    Typed variables, arithmetic, comparisons, if/else, and string concatenation.
02. **Bank Account Ledger** — `02_bank_account_ledger.nxs`
    Assignments, compound assignments, arithmetic, and conditional balance checks.
03. **Temperature Converter** — `03_temperature_converter.nxs`
    Float arithmetic, unary negation, and conditional ranges.
04. **Inventory Management** — `04_inventory_management.nxs`
    While loops, nested conditions, compound assignments, and stock alerts.
05. **Countdown and Launch** — `05_countdown_and_launch.nxs`
    While loop, postfix decrement, prefix increment, and loop conditions.
06. **Factorial Calculator** — `06_factorial_calculator.nxs`
    Loop accumulation, multiplication, and postfix increment.
07. **Fibonacci Sequence** — `07_fibonacci_sequence.nxs`
    Multiple variables updated inside a while loop.
08. **Prime Number Checker** — `08_prime_number_checker.nxs`
    Nested loops, modulo, Boolean state, and logical conditions.
09. **Grade Classifier** — `09_grade_classifier.nxs`
    Nested if/else decision tree and Boolean equality.
10. **Nested Scope and Shadowing** — `10_nested_scope_and_shadowing.nxs`
    Nested blocks, local variables, and variable shadowing.
11. **String Message Builder** — `11_string_message_builder.nxs`
    String concatenation with int, float, and bool values.
12. **Operator Precedence Lab** — `12_operator_precedence_lab.nxs`
    Arithmetic precedence, grouping, unary operators, and comparisons.
13. **Logical Access Control** — `13_logical_access_control.nxs`
    Logical AND, OR, NOT, equality, and nested conditions.
14. **Float Measurement Summary** — `14_float_measurement_summary.nxs`
    Float variables, float arithmetic, comparisons, and formatted output.
15. **Multiplication Table** — `15_multiplication_table.nxs`
    Nested while loops and repeated arithmetic.
16. **Shopping Cart and Receipt** — `16_shopping_cart.nxs`
    Integer billing, compound assignments, conditions, and string output.
17. **Course Registration Decision** — `17_course_registration.nxs`
    Boolean combinations and conditional course eligibility.
18. **Boolean Truth Table** — `18_boolean_truth_table.nxs`
    Boolean equality and logical expressions evaluated over fixed cases.
19. **Prefix and Postfix Demonstration** — `19_prefix_postfix_demonstration.nxs`
    Direct printing of prefix/postfix increment and decrement expressions.
20. **Compound Assignment Workout** — `20_compound_assignment_workout.nxs`
    All five compound assignment operators and their resulting values.
21. **Project Build Status Report** — `21_project_build_status.nxs`
    Nested conditions, string composition, Boolean flags, and numeric values.
22. **Rectangle Geometry Calculator** — `22_rectangle_geometry.nxs`
    Float calculations, comparisons, and unary negation.
23. **Work Shift Tracker** — `23_work_shift_tracker.nxs`
    Loop counters, totals, compound assignment, and conditional overtime.
24. **Arcade Score Tracker** — `24_arcade_score_tracker.nxs`
    Increment/decrement, score accumulation, conditions, and high-score status.
25. **Full NEXUS Language Showcase** — `25_full_language_showcase.nxs`
    A longer integrated program combining declarations, all types, scopes, loops, conditions, operators, concatenation, and increments.

## Run one program

Open PowerShell in the NEXUS project directory and run:

```powershell
cargo run -- .\NEXUS_Practice_Programs\programs\01_student_result_report.nxs
```

Change the filename to run another program. The compiler creates its five analysis reports beside each `.nxs` file.

## Run all 25 programs

Copy the `NEXUS_Practice_Programs` folder into the NEXUS project root (next to `Cargo.toml`), then run:

```powershell
powershell -ExecutionPolicy Bypass -File .\NEXUS_Practice_Programs\run_all.ps1
```

The script builds NEXUS once, runs every `.nxs` file, compares the output with the matching file in `expected`, and prints PASS/FAIL. It stops and shows the output for a failing program.

## Notes

- All programs use only the syntax and types documented in the current Language Reference.
- Expected output is provided for comparison.
- Some examples intentionally use loops and repeated calculations to exercise the VM.
- These examples use fixed data because the current language has no input statement.
- `01` through `25` are independent. Run them one at a time or use the script.
