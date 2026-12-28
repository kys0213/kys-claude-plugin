use assert_cmd::Command;
use std::path::{Path, PathBuf};

const PLUGIN_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

fn dir_names(path: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(path)
        .unwrap()
        .map(|e| e.unwrap())
        .filter(|e| e.file_type().unwrap().is_dir())
        .map(|e| e.file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

fn markdown_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(markdown_files(&path));
        } else if path.extension().is_some_and(|x| x == "md") {
            files.push(path);
        }
    }
    files.sort();
    files
}

fn contains_any(text: &str, words: &[&str]) -> bool {
    words.iter().any(|word| text.contains(word))
}

fn misstates_rule_loading(sentence: &str) -> bool {
    let about_rule_loading = contains_any(sentence, &["규칙", "룰", "지침"])
        && contains_any(sentence, &["로드", "주입"])
        && sentence.contains("Read");
    let omits_a_tool = !sentence.contains("Edit") || !sentence.contains("Write");
    let compact: String = sentence.split_whitespace().collect();
    let denies_edit_or_write = contains_any(
        &compact,
        &[
            "Edit로는로드되지않",
            "Edit로는주입되지않",
            "Write로는로드되지않",
            "Write로는주입되지않",
        ],
    );
    about_rule_loading && (omits_a_tool || denies_edit_or_write)
}

#[test]
fn flags_sentences_that_misstate_rule_loading() {
    for sentence in [
        "지침은 그 이름의 파일을 Read 할 때만 로드된다",
        "룰은 Read·Edit 로 다룰 때 로드된다",
        "규칙은 Read 할 때만 주입되고 새 파일 Write 로는 주입되지 않는다",
        "규칙은 Read 로 로드되고 Edit, Write로는 로드되지 않는다",
    ] {
        assert!(misstates_rule_loading(sentence), "{sentence}");
    }
}

#[test]
fn accepts_correct_or_unrelated_sentences() {
    for sentence in [
        "파일을 Read해서 데이터를 로드한다",
        "규칙은 Read, Edit, Write 로 파일을 다룰 때 로드된다",
        "규칙은 `Read`/`Edit`/`Write` 로 다룰 때 주입된다",
        "규칙은 Read·Edit·Write 로는 로드되고 `sed -i` 로는 로드되지 않는다",
    ] {
        assert!(!misstates_rule_loading(sentence), "{sentence}");
    }
}

#[test]
fn installed_rules_do_not_tie_loading_to_read_alone() {
    let sources = Path::new(PLUGIN_ROOT).join("rules/code-style");
    let langs = dir_names(&sources.join("lang"));
    let project = tempfile::TempDir::new().unwrap();

    let mut cmd = Command::cargo_bin("atelier").unwrap();
    cmd.args(["code-style", "install", "--plugin-root", PLUGIN_ROOT])
        .arg("--project-dir")
        .arg(project.path());
    for lang in &langs {
        cmd.args(["--lang", lang]);
    }
    for app in dir_names(&sources.join("app")) {
        cmd.args(["--app", &app]);
    }
    cmd.assert().success();

    let installed = project.path().join(".claude/rules/atelier/code-style");
    let files = markdown_files(&installed);
    assert_eq!(files.len(), markdown_files(&sources).len());

    let stale: Vec<String> = files
        .iter()
        .flat_map(|file| {
            let text = std::fs::read_to_string(file).unwrap();
            let name = file.strip_prefix(&installed).unwrap().display().to_string();
            text.lines()
                .enumerate()
                .flat_map(|(i, line)| line.split(". ").map(move |s| (i + 1, s)))
                .filter(|(_, sentence)| misstates_rule_loading(sentence))
                .map(|(line, sentence)| format!("{name}:{line}: {sentence}"))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(stale.is_empty(), "{}", stale.join("\n"));
}
