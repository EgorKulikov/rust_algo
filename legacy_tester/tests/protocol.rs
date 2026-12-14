//! What a task does when it is run by the CHelper IDE plugin, which tells it what to do through
//! its environment: `CHELPER_TEAMCITY`, `CHELPER_TESTS`, `CHELPER_SKIP_TESTS` and `CHELPER_STRESS`.
//!
//! Each test makes a small workspace with one task, `sum`, and runs the task in it as a process of
//! its own: this test binary again, as the test `task` below.
#![cfg(not(feature = "test"))]

use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::{TaskType, TestType};
use std::path::{Path, PathBuf};
use std::process::Command;
use legacy_tester::test_set::GeneratedTestSet;

static SINGLE: TestType = TestType::Single;
static TWICE: TestType = TestType::RunTwiceSingle;
static CLASSIC: TaskType = TaskType::Classic;

/// The solution of `sum`: two numbers in, their sum out.
fn sum(mut input: Input, mut output: Output) -> bool {
    let a: i64 = input.read();
    let b: i64 = input.read();
    output.print_line(a + b);
    output.flush();
    true
}

/// A "run twice" solution: the first run adds, the second doubles what the first printed.
fn twice(mut input: Input, mut output: Output) -> bool {
    let run = input.next_token().unwrap();
    if run == b"first" {
        let a: i64 = input.read();
        let b: i64 = input.read();
        output.print_line(a + b);
    } else {
        let s: i64 = input.read();
        output.print_line(2 * s);
    }
    output.flush();
    true
}

/// Tests 1 and 2 have the right answer, the third one a wrong one.
struct Stress;

impl GeneratedTestSet for Stress {
    type TestId = usize;

    fn tests(&self) -> impl Iterator<Item = Self::TestId> {
        1..
    }

    fn input(&self, test: &Self::TestId, out: &mut Output) {
        out.print_line((*test, 10 * *test));
    }

    fn output(&self, test: &Self::TestId, _input: &mut Input, out: &mut Output) -> bool {
        out.print_line(if *test == 3 { 0 } else { 11 * *test });
        true
    }
}

/// The task itself; does nothing when the tests of this file are run as tests.
#[test]
fn task() {
    let Ok(kind) = std::env::var("PROTOCOL_TASK") else {
        return;
    };
    let mut task = if kind == "twice" {
        legacy_tester::Task::new("sum", twice, &TWICE, &CLASSIC)
    } else {
        legacy_tester::Task::new("sum", sum, &SINGLE, &CLASSIC)
    };
    if kind == "stress" {
        task.stress(Stress);
    }
    println!("RESULT {}", task.run());
}

struct Workspace {
    root: PathBuf,
}

impl Workspace {
    /// `tests` are name, input and answer; they go to `<tasks>/sum/tests/<name><extension>`.
    fn new(name: &str, properties: Option<&str>, tests: &str, tests_of: &[(&str, &str, &str)]) -> Self {
        let root = std::env::temp_dir().join(format!("tester-protocol-{}-{}", std::process::id(), name));
        let _ = std::fs::remove_dir_all(&root);
        let directory = root.join(tests);
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(root.join("Cargo.toml"), "[workspace]\n").unwrap();
        if let Some(properties) = properties {
            std::fs::write(root.join("chelper.properties"), properties).unwrap();
        }
        std::fs::write(directory.parent().unwrap().join("task.json"), "{\"timeLimit\": 5000}").unwrap();
        for (file, input, answer) in tests_of {
            let (input_name, answer_name) = file.split_once(' ').unwrap();
            std::fs::write(directory.join(input_name), input).unwrap();
            std::fs::write(directory.join(answer_name), answer).unwrap();
        }
        Workspace { root }
    }

    /// Two tests that pass and, between them, one with a wrong answer.
    fn usual(name: &str) -> Self {
        Self::new(
            name,
            None,
            "tasks/sum/tests",
            &[("1.in 1.ans", "1 2\n", "3\n"), ("2.in 2.ans", "2 2\n", "5\n"), ("big.in big.ans", "100 200\n", "300\n")],
        )
    }

    /// Runs the task in the workspace and gives what it printed.
    fn run(&self, kind: &str, environment: &[(&str, &str)]) -> String {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command.args(["task", "--exact", "--nocapture", "--test-threads", "1"]).current_dir(&self.root);
        for variable in ["CHELPER_TEAMCITY", "CHELPER_TESTS", "CHELPER_SKIP_TESTS", "CHELPER_STRESS"] {
            command.env_remove(variable);
        }
        command.env("PROTOCOL_TASK", kind).envs(environment.iter().copied());
        let output = command.output().unwrap();
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn file(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(self.root.join(path)).ok()
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(Path::new(&self.root));
    }
}

fn messages(output: &str) -> Vec<&str> {
    output.lines().filter(|line| line.starts_with("##teamcity[")).collect()
}

#[test]
fn tests_are_reported_to_the_ide_when_it_asks() {
    let workspace = Workspace::usual("report");
    let output = workspace.run("sum", &[("CHELPER_TEAMCITY", "1")]);
    assert!(output.contains("RESULT false"), "{output}");
    let messages = messages(&output);
    assert_eq!(messages[0], "##teamcity[testSuiteStarted name='Sample tests']", "{output}");
    // a test kept in files is reported with where it is
    assert_eq!(messages[1], "##teamcity[testStarted name='Test 1' locationHint='chelper-rust://sum/1']");
    assert!(messages[2].starts_with("##teamcity[testFinished name='Test 1' duration='"), "{output}");
    assert_eq!(messages[3], "##teamcity[testStarted name='Test 2' locationHint='chelper-rust://sum/2']");
    // a wrong answer comes with both sides, for the IDE to show the difference
    assert!(messages[4].starts_with("##teamcity[testFailed name='Test 2' message='Wrong Answer"), "{output}");
    assert!(messages[4].ends_with("type='comparisonFailure' expected='5|n' actual='4|n']"), "{output}");
    assert!(messages[5].starts_with("##teamcity[testFinished name='Test 2'"), "{output}");
    assert_eq!(messages[6], "##teamcity[testStarted name='Test big' locationHint='chelper-rust://sum/big']");
    assert_eq!(*messages.last().unwrap(), "##teamcity[testSuiteFinished name='Sample tests']");
    assert_eq!(messages.len(), 9, "{output}");
    // the output of a test is kept next to it
    assert_eq!(workspace.file("tasks/sum/tests/2.out").as_deref(), Some("4\n"));

    // nobody asked: nothing is reported
    let output = workspace.run("sum", &[]);
    assert!(output.contains("RESULT false"), "{output}");
    assert!(!output.contains("##teamcity"), "{output}");
}

#[test]
fn only_the_tests_asked_for_are_run() {
    let workspace = Workspace::usual("selected");
    let output = workspace.run("sum", &[("CHELPER_TEAMCITY", "1"), ("CHELPER_TESTS", "big, 1")]);
    assert!(output.contains("RESULT true"), "{output}");
    let started: Vec<&str> = messages(&output).into_iter().filter(|m| m.contains("testStarted")).collect();
    assert_eq!(started.len(), 2, "{output}");
    assert!(started[0].contains("'Test 1'") && started[1].contains("'Test big'"), "{output}");
    // they win over the tests that are switched off
    let output = workspace.run(
        "sum",
        &[("CHELPER_TEAMCITY", "1"), ("CHELPER_TESTS", "2"), ("CHELPER_SKIP_TESTS", "2")],
    );
    assert!(output.contains("testStarted name='Test 2'"), "{output}");
}

#[test]
fn tests_switched_off_are_skipped() {
    let workspace = Workspace::usual("skipped");
    let output = workspace.run("sum", &[("CHELPER_TEAMCITY", "1"), ("CHELPER_SKIP_TESTS", "2")]);
    assert!(output.contains("RESULT true"), "{output}");
    assert!(
        output.contains("##teamcity[testIgnored name='Test 2' message='Test is switched off']"),
        "{output}"
    );
    assert!(!output.contains("testStarted name='Test 2'"), "{output}");
    assert!(output.contains("testStarted name='Test big'"), "{output}");
}

#[test]
fn a_stress_run_keeps_the_test_that_fails() {
    let workspace = Workspace::usual("stress");
    let output = workspace.run("stress", &[("CHELPER_TEAMCITY", "1"), ("CHELPER_STRESS", "1")]);
    assert!(output.contains("RESULT false"), "{output}");
    assert!(output.contains("Added to the task as test _1"), "{output}");
    assert_eq!(workspace.file("tasks/sum/tests/_1.in").as_deref(), Some("3 30\n"));
    assert_eq!(workspace.file("tasks/sum/tests/_1.ans").as_deref(), Some("0\n"));
    // the set is one test for the IDE, and the sample tests are not run
    let messages = messages(&output);
    assert_eq!(messages[0], "##teamcity[testStarted name='Stress test']", "{output}");
    assert!(messages[1].starts_with("##teamcity[testFailed name='Stress test' message='Test 3: Wrong Answer"), "{output}");
    assert_eq!(messages.len(), 3, "{output}");
    // the next one that fails gets the next name
    workspace.run("stress", &[("CHELPER_STRESS", "1")]);
    assert_eq!(workspace.file("tasks/sum/tests/_2.in").as_deref(), Some("3 30\n"));

    // without the request the stress set is not run
    let output = workspace.run("stress", &[("CHELPER_TESTS", "1")]);
    assert!(output.contains("RESULT true") && !output.contains("Stress test"), "{output}");

    // a task without a stress set says so, to the IDE as a test that failed
    let output = workspace.run("sum", &[("CHELPER_TEAMCITY", "1"), ("CHELPER_STRESS", "1")]);
    assert!(output.contains("RESULT false"), "{output}");
    assert!(
        output.contains("##teamcity[testFailed name='Stress test' message='The task has no stress set: create src/stress.rs']"),
        "{output}"
    );
}

#[test]
fn the_layout_is_the_one_of_the_project_settings() {
    let workspace = Workspace::new(
        "layout",
        Some("# as the plugin writes it\nlanguage=rust\ndefaultDirectory=problems/now\ninputExtension=.txt\nanswerExtension = .key\n"),
        "problems/now/sum/tests",
        &[("1.txt 1.key", "1 2\n", "3\n"), ("2.in 2.ans", "1 2\n", "4\n")],
    );
    let output = workspace.run("sum", &[("CHELPER_TEAMCITY", "1")]);
    assert!(output.contains("RESULT true"), "{output}");
    assert!(output.contains("testStarted name='Test 1'") && !output.contains("'Test 2'"), "{output}");
    assert_eq!(workspace.file("problems/now/sum/tests/1.out").as_deref(), Some("3\n"));
}

#[test]
fn a_run_twice_task_is_run_twice() {
    let workspace = Workspace::new(
        "twice",
        None,
        "tasks/sum/tests",
        &[("1.in 1.ans", "first\n1 2\n", "6\n"), ("2.in 2.ans", "first\n5 5\n", "21\n")],
    );
    let output = workspace.run("twice", &[("CHELPER_TEAMCITY", "1")]);
    assert!(output.contains("RESULT false"), "{output}");
    let failed: Vec<&str> = messages(&output).into_iter().filter(|m| m.contains("testFailed")).collect();
    assert_eq!(failed.len(), 1, "{output}");
    assert!(failed[0].contains("name='Test 2'"), "{output}");
}
