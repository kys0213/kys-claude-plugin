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

fn omits_edit_and_write(sentence: &str) -> bool {
    let about_loading = sentence.contains("로드") || sentence.contains("주입");
    about_loading && sentence.contains("Read") && !sentence.contains("Read·Edit·Write")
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
                .filter(|(_, sentence)| omits_edit_and_write(sentence))
                .map(|(line, sentence)| format!("{name}:{line}: {sentence}"))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(stale.is_empty(), "{}", stale.join("\n"));
}
