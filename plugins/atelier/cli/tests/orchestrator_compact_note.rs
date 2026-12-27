//! End-to-end black-box tests for `atelier orchestrator compact-note`. The
//! output never varies with input: stdin is ignored
//! entirely, the process always exits 0, and stdout is one line of
//! `{"instructions": "..."}` with a non-empty instruction string.

use assert_cmd::Command;
use serde_json::Value;

fn atelier() -> Command {
    Command::cargo_bin("atelier").expect("locate `atelier` cargo binary")
}

fn instructions_for(stdin: &str) -> String {
    let output = atelier()
        .args(["orchestrator", "compact-note"])
        .write_stdin(stdin)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let stdout = String::from_utf8(output).expect("stdout is UTF-8");
    assert_eq!(
        stdout.lines().count(),
        1,
        "expected exactly one line of stdout, got: {stdout:?}"
    );
    let value: Value = serde_json::from_str(stdout.trim_end()).expect("valid JSON on stdout");
    value["instructions"]
        .as_str()
        .expect("instructions is a string")
        .to_string()
}

#[test]
fn empty_stdin_yields_nonempty_instructions() {
    let instructions = instructions_for("");
    assert!(!instructions.trim().is_empty());
}

#[test]
fn instructions_mention_key_phrases() {
    let instructions = instructions_for("");
    assert!(instructions.contains("epic"));
    assert!(instructions.contains("log_dir"));
    assert!(instructions.contains("무시"));
}

#[test]
fn summary_keeps_task_state_for_reference() {
    let instructions = instructions_for("");
    assert!(instructions.contains("log_dir 안의 작업 상태 파일(tasks.md) 경로"));
    assert!(instructions.contains("각 task 의 id 와 상태, 남은 작업을 참고용으로 옮겨 적으세요."));
}

#[test]
fn existing_task_state_file_wins_over_the_summary() {
    let instructions = instructions_for("");
    assert!(instructions
        .contains("작업 상태 파일이 있으면 파일을 읽어 요약의 상태 대신 파일의 상태를 믿고,"));
}

#[test]
fn missing_task_state_file_is_rebuilt_from_the_summary_checked_against_git() {
    let instructions = instructions_for("");
    assert!(instructions.contains(
        "파일이 없으면 요약의 상태를 git 의 브랜치 · 커밋과 대조한 뒤 파일을 다시 만든다."
    ));
}

#[test]
fn arbitrary_stdin_does_not_change_the_output() {
    let baseline = instructions_for("");
    assert_eq!(instructions_for(r#"{"foo":"bar"}"#), baseline);
    assert_eq!(instructions_for("not json"), baseline);
    assert_eq!(instructions_for("garbage \x00 bytes"), baseline);
}
