use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_TEST_ID: AtomicUsize = AtomicUsize::new(0);

fn run_nexus_program(source: &str) -> std::process::Output {
    // Give every test a separate temporary directory.
    let test_id = NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed);

    let test_dir =
        std::env::temp_dir().join(format!("nexus_test_{}_{}", std::process::id(), test_id));

    std::fs::create_dir_all(&test_dir).expect("Failed to create temporary test directory");

    std::fs::write(test_dir.join("test.nxs"), source).expect("Failed to write test source");

    let output = Command::new(env!("CARGO_BIN_EXE_nexus"))
        .arg("test.nxs")
        .current_dir(&test_dir)
        .output()
        .expect("Failed to execute NEXUS compiler");

    std::fs::remove_dir_all(&test_dir).expect("Failed to remove temporary test directory");

    output
}

#[test]
fn nested_control_flow_executes_correctly() {
    let source = r#"
        let outer: int = 0;
        let inner: int = 0;

        while (outer < 2) {
            inner = 0;

            while (inner < 2) {
                if (outer == inner) {
                    print("equal");
                } else {
                    print("different");
                }

                inner = inner + 1;
            }

            outer = outer + 1;
        }
    "#;

    let output = run_nexus_program(source);
    let stdout = String::from_utf8_lossy(&output.stdout);

    let expected = "equal\ndifferent\ndifferent\nequal";

    assert!(stdout.contains(expected), "Unexpected output:\n{}", stdout);
    assert!(
        output.status.success(),
        "NEXUS should exit successfully. stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn false_conditions_execute_correctly() {
    let source = r#"
        if (false) {
            print("wrong if branch");
        } else {
            print("else branch");
        }

        while (false) {
            print("wrong loop");
        }

        print("finished");
    "#;

    let output = run_nexus_program(source);
    let stdout = String::from_utf8_lossy(&output.stdout);

    let expected = "else branch\nfinished";

    assert!(stdout.contains(expected), "Unexpected output:\n{}", stdout);

    assert!(!stdout.contains("wrong if branch"));
    assert!(!stdout.contains("wrong loop"));
    assert!(
        output.status.success(),
        "NEXUS should exit successfully. stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn arithmetic_precedence_executes_correctly() {
    let source = r#"
        let result: int = 2 + 3 * 4;
        print(result);
    "#;

    let output = run_nexus_program(source);
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        stdout.contains("14"),
        "Expected arithmetic result 14.\nActual output:\n{}",
        stdout
    );
    assert!(
        output.status.success(),
        "NEXUS should exit successfully. stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn compound_assignment_and_increment_decrement_execute_correctly() {
    let source = r#"
        let value: int = 10;
        value += 5;
        print(value);
        value -= 2;
        value *= 2;
        value /= 2;
        value %= 5;
        value++;
        ++value;
        value--;
        --value;
        print(value);
    "#;

    let output = run_nexus_program(source);
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        output.status.success(),
        "Compilation/execution failed.\nstderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout.contains("15\n3"),
        "Expected values 15 and 3.\nstdout:\n{}",
        stdout
    );
}

#[test]
fn string_compound_addition_uses_string_concatenation() {
    let source = r#"
        let message: string = "Count: ";
        message += 3;
        print(message);
    "#;

    let output = run_nexus_program(source);
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        output.status.success(),
        "Compilation/execution failed.\nstderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout.contains("Count: 3"),
        "Unexpected output:\n{}",
        stdout
    );
}

#[test]
fn incrementing_non_integer_variable_is_rejected() {
    let test_id = NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed);
    let test_dir = std::env::temp_dir().join(format!(
        "nexus_increment_type_test_{}_{}",
        std::process::id(),
        test_id
    ));

    std::fs::create_dir_all(&test_dir).expect("Failed to create temporary test directory");
    std::fs::write(
        test_dir.join("test.nxs"),
        "let active: bool = true; print(active++);",
    )
    .expect("Failed to write test source");

    let output = Command::new(env!("CARGO_BIN_EXE_nexus"))
        .arg("test.nxs")
        .current_dir(&test_dir)
        .output()
        .expect("Failed to execute NEXUS compiler");

    let semantic_report =
        std::fs::read_to_string(test_dir.join("test_reports").join("test_semantic.txt"))
            .expect("Failed to read semantic report");
    std::fs::remove_dir_all(&test_dir).expect("Failed to remove temporary test directory");

    assert!(
        !output.status.success(),
        "A Boolean variable must not be incrementable."
    );
    assert!(
        semantic_report.contains("cannot be applied"),
        "Expected an invalid increment type diagnostic.\nSemantic report:\n{}",
        semantic_report
    );
}

#[test]
fn prefix_and_postfix_increment_decrement_print_the_correct_values() {
    let source = r#"
        let value: int = 5;
        print(value++);
        print(value);
        print(++value);
        print(value--);
        print(--value);
        print(value);
    "#;

    let output = run_nexus_program(source);
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        output.status.success(),
        "Compilation/execution failed.\nstderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout.contains("5\n6\n7\n7\n5\n5"),
        "Prefix/postfix operations returned unexpected values.\nstdout:\n{}",
        stdout
    );
}

#[test]
fn increments_can_be_used_inside_larger_print_expressions() {
    let source = r#"
        let value: int = 3;
        print(value++ + ++value);
        print(value);
    "#;

    let output = run_nexus_program(source);
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        output.status.success(),
        "Compilation/execution failed.\nstderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout.contains("8\n5"),
        "Expected postfix 3 + prefix 5 = 8, followed by 5.\nstdout:\n{}",
        stdout
    );
}

#[test]
fn runtime_error_displays_source_location() {
    let source = "let result: int = 10 / 0;\nprint(result);";

    let test_id = NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed);

    let test_dir = std::env::temp_dir().join(format!(
        "nexus_runtime_error_test_{}_{}",
        std::process::id(),
        test_id
    ));

    std::fs::create_dir_all(&test_dir).expect("Failed to create temporary test directory");

    std::fs::write(test_dir.join("program.nxs"), source).expect("Failed to write test source");

    let output = Command::new(env!("CARGO_BIN_EXE_nexus"))
        .arg("program.nxs")
        .current_dir(&test_dir)
        .output()
        .expect("Failed to execute NEXUS compiler");

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        stderr.contains("Division by zero"),
        "Expected division-by-zero error.\nstderr:\n{}",
        stderr
    );

    assert!(
        stderr.contains("program.nxs:1:"),
        "Expected source filename and line number.\nstderr:\n{}",
        stderr
    );

    assert!(
        stderr.contains(source.lines().next().unwrap()),
        "Expected source code excerpt.\nstderr:\n{}",
        stderr
    );

    assert!(
        stderr.contains("^"),
        "Expected caret pointing to the error location.\nstderr:\n{}",
        stderr
    );

    assert!(
        !output.status.success(),
        "NEXUS should return a failure exit code for runtime errors"
    );

    std::fs::remove_dir_all(&test_dir).expect("Failed to remove temporary test directory");
}

#[test]
fn lexical_error_returns_failure_exit_code() {
    let output = run_nexus_program("@");

    assert!(
        !output.status.success(),
        "NEXUS should fail when the source contains an invalid character"
    );
}

#[test]
fn syntax_error_returns_failure_exit_code() {
    let source = "let value: int = ;";
    let output = run_nexus_program(source);

    assert!(
        !output.status.success(),
        "NEXUS should fail when the source contains invalid syntax"
    );
}

#[test]
fn semantic_error_returns_failure_exit_code() {
    let source = "print(missing);";
    let output = run_nexus_program(source);

    assert!(
        !output.status.success(),
        "NEXUS should fail when a variable is undefined"
    );
}

#[test]
fn missing_source_file_returns_failure_exit_code() {
    let test_id = NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed);

    let test_dir = std::env::temp_dir().join(format!(
        "nexus_missing_file_test_{}_{}",
        std::process::id(),
        test_id
    ));

    std::fs::create_dir_all(&test_dir).expect("Failed to create temporary directory");

    // Intentionally do not create test.nxs.

    let output = Command::new(env!("CARGO_BIN_EXE_nexus"))
        .current_dir(&test_dir)
        .output()
        .expect("Failed to execute NEXUS compiler");

    assert!(
        !output.status.success(),
        "NEXUS should fail when the source file is missing"
    );

    std::fs::remove_dir_all(&test_dir).expect("Failed to remove temporary directory");
}

#[test]
fn unsupported_source_extension_returns_failure_exit_code() {
    let test_id = NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed);
    let test_dir =
        std::env::temp_dir().join(format!("nexus_test_{}_{}", std::process::id(), test_id));

    std::fs::create_dir_all(&test_dir).expect("Failed to create test directory");

    std::fs::write(test_dir.join("program.txt"), "print(10);")
        .expect("Failed to write test source");

    let output = Command::new(env!("CARGO_BIN_EXE_nexus"))
        .arg("program.txt")
        .current_dir(&test_dir)
        .output()
        .expect("Failed to execute NEXUS");

    std::fs::remove_dir_all(&test_dir).expect("Failed to remove test directory");

    assert!(!output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Unsupported file extension"));
}

#[test]
fn nonexistent_source_file_returns_failure_exit_code() {
    let output = Command::new(env!("CARGO_BIN_EXE_nexus"))
        .arg("missing.nxs")
        .output()
        .expect("Failed to execute NEXUS");

    assert!(!output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(stderr.contains("missing.nxs"));
    assert!(stderr.contains("Error reading"));
}

#[test]
fn too_many_arguments_returns_failure_exit_code() {
    let output = Command::new(env!("CARGO_BIN_EXE_nexus"))
        .arg("first.nxs")
        .arg("second.nxs")
        .output()
        .expect("Failed to execute NEXUS");

    assert!(!output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(stderr.contains("Too many arguments"));
    assert!(stderr.contains("Usage:"));
}

#[test]
fn compiler_reports_are_created_in_dedicated_directory_beside_source_file() {
    let test_id = NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed);
    let test_dir =
        std::env::temp_dir().join(format!("nexus_test_{}_{}", std::process::id(), test_id));

    let examples_dir = test_dir.join("examples");

    std::fs::create_dir_all(&examples_dir).expect("Failed to create examples directory");

    std::fs::write(examples_dir.join("hello.nxs"), "print(42);")
        .expect("Failed to write source file");

    let output = Command::new(env!("CARGO_BIN_EXE_nexus"))
        .arg("examples/hello.nxs")
        .current_dir(&test_dir)
        .output()
        .expect("Failed to execute NEXUS");

    assert!(output.status.success());

    let expected_reports = [
        "hello_lexer.txt",
        "hello_parser.txt",
        "hello_semantic.txt",
        "hello_ir.txt",
        "hello_bytecode.txt",
    ];

    for report in expected_reports {
        assert!(
            examples_dir.join("hello_reports").join(report).exists(),
            "Expected report '{}' was not created",
            report
        );
    }

    std::fs::remove_dir_all(&test_dir).expect("Failed to remove test directory");
}

#[test]
fn mixed_type_string_concatenation_executes_correctly() {
    let source = r#"
        let x: int = 10;
        let price: float = 2.5;
        let active: bool = true;

        print("hello " + x);
        print("price: " + price);
        print(active + " is ready");
        print(price + " USD");
        print("Total: " + (x + 5));
    "#;

    let output = run_nexus_program(source);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let expected = "hello 10\nprice: 2.5\ntrue is ready\n2.5 USD\nTotal: 15";

    assert!(
        output.status.success(),
        "NEXUS should execute mixed-type string concatenation.\nstdout:\n{}\nstderr:\n{}",
        stdout,
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout.contains(expected),
        "Expected output:\n{}\nActual output:\n{}",
        expected,
        stdout
    );
}

#[test]
fn report_creation_failure_returns_clear_error_without_panicking() {
    let test_id = NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed);
    let test_dir = std::env::temp_dir().join(format!(
        "nexus_report_failure_test_{}_{}",
        std::process::id(),
        test_id
    ));

    std::fs::create_dir_all(&test_dir).expect("Failed to create temporary directory");
    std::fs::write(test_dir.join("test.nxs"), "print(42);").expect("Failed to write source file");

    // Create the report directory, then make the lexer report path a directory.
    // File::create will fail when NEXUS attempts to create the lexer report.
    let report_dir = test_dir.join("test_reports");

    std::fs::create_dir(&report_dir).expect("Failed to create report directory");

    std::fs::create_dir(report_dir.join("test_lexer.txt"))
        .expect("Failed to create conflicting report path");

    let output = Command::new(env!("CARGO_BIN_EXE_nexus"))
        .arg("test.nxs")
        .current_dir(&test_dir)
        .output()
        .expect("Failed to execute NEXUS compiler");

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        !output.status.success(),
        "NEXUS should return failure when a report cannot be created"
    );
    assert!(
        stderr.contains("Error creating lexer report"),
        "Expected a clear report creation error. stderr:\n{}",
        stderr
    );
    assert!(
        !stderr.contains("panicked"),
        "Report creation failure should not panic. stderr:\n{}",
        stderr
    );

    std::fs::remove_dir_all(&test_dir).expect("Failed to remove temporary directory");
}

#[test]
fn help_flag_displays_usage_and_returns_success() {
    let output = Command::new(env!("CARGO_BIN_EXE_nexus"))
        .arg("--help")
        .output()
        .expect("Failed to execute NEXUS");

    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(output.status.success());
    assert!(stdout.contains("USAGE:"));
    assert!(stdout.contains("--help"));
    assert!(stdout.contains("--version"));
}

#[test]
fn version_flag_displays_version_and_returns_success() {
    let output = Command::new(env!("CARGO_BIN_EXE_nexus"))
        .arg("--version")
        .output()
        .expect("Failed to execute NEXUS");

    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(output.status.success());
    assert!(stdout.contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn absolute_source_path_with_spaces_works_from_another_directory() {
    let test_id = NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed);

    let test_dir = std::env::temp_dir().join(format!(
        "nexus_path_test_{}_{}",
        std::process::id(),
        test_id
    ));

    let source_dir = test_dir.join("examples with spaces");
    let source_path = source_dir.join("hello world.nxs");

    std::fs::create_dir_all(&source_dir).expect("Failed to create source directory");

    std::fs::write(&source_path, "print(42);").expect("Failed to write source file");

    let output = Command::new(env!("CARGO_BIN_EXE_nexus"))
        .arg(&source_path)
        .current_dir(&test_dir)
        .output()
        .expect("Failed to execute NEXUS");

    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        output.status.success(),
        "NEXUS failed.\nstdout:\n{}\nstderr:\n{}",
        stdout,
        String::from_utf8_lossy(&output.stderr)
    );

    assert!(
        stdout.contains("42"),
        "Expected program output 42.\nstdout:\n{}",
        stdout
    );

    let expected_reports = [
        "hello world_lexer.txt",
        "hello world_parser.txt",
        "hello world_semantic.txt",
        "hello world_ir.txt",
        "hello world_bytecode.txt",
    ];

    for report in expected_reports {
        assert!(
            source_dir.join("hello world_reports").join(report).exists(),
            "Expected report '{}' beside the source file",
            report
        );
    }

    std::fs::remove_dir_all(&test_dir).expect("Failed to remove temporary test directory");
}
