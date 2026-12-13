use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_TEST_ID: AtomicUsize = AtomicUsize::new(0);

fn run_nexus_program(source: &str) -> String {
    // Give every test a separate temporary directory.
    let test_id = NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed);

    let test_dir =
        std::env::temp_dir().join(format!("nexus_test_{}_{}", std::process::id(), test_id));

    std::fs::create_dir_all(&test_dir).expect("Failed to create temporary test directory");

    std::fs::write(test_dir.join("test.nxs"), source).expect("Failed to write test source");

    let output = Command::new(env!("CARGO_BIN_EXE_nexus"))
        .current_dir(&test_dir)
        .output()
        .expect("Failed to execute NEXUS compiler");

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "Compiler process failed.\nstdout:\n{}\nstderr:\n{}",
        stdout,
        stderr
    );

    std::fs::remove_dir_all(&test_dir).expect("Failed to remove temporary test directory");

    stdout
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

    let expected = "equal\ndifferent\ndifferent\nequal";

    assert!(output.contains(expected), "Unexpected output:\n{}", output);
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

    let expected = "else branch\nfinished";

    assert!(output.contains(expected), "Unexpected output:\n{}", output);

    assert!(!output.contains("wrong if branch"));
    assert!(!output.contains("wrong loop"));
}

#[test]
fn arithmetic_precedence_executes_correctly() {
    let source = r#"
        let result: int = 2 + 3 * 4;
        print(result);
    "#;

    let output = run_nexus_program(source);

    assert!(
        output.contains("14"),
        "Expected arithmetic result 14.\nActual output:\n{}",
        output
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

    std::fs::write(test_dir.join("test.nxs"), source).expect("Failed to write test source");

    let output = Command::new(env!("CARGO_BIN_EXE_nexus"))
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
        stderr.contains("test.nxs:1:"),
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

    std::fs::remove_dir_all(&test_dir).expect("Failed to remove temporary test directory");
}
