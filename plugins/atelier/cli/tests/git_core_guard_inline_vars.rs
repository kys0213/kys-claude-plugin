//! Verdicts for write targets spelled through a variable assigned earlier in
//! the same command line. `@OUT@` is a directory outside every repository and
//! `@REPO@` is the project, whose current branch is protected.

mod git_mocks;

use atelier::git::core::guard::{create_guard_service, GuardService};
use atelier::git::types::{GuardInput, GuardOutput, GuardTarget, GuardVerdict, OpaqueExecPolicy};
use git_mocks::{MockGit, MockGitFactory};

fn judge(command: &str) -> GuardOutput {
    let repo = tempfile::tempdir().unwrap();
    std::fs::create_dir(repo.path().join(".git")).unwrap();
    let out = tempfile::tempdir().unwrap();
    let command = command
        .replace("@OUT@", &out.path().to_string_lossy())
        .replace("@REPO@", &repo.path().to_string_lossy());
    let input = GuardInput {
        target: GuardTarget::Commit {
            command: Some(command),
            cwd: None,
        },
        project_dir: repo.path().to_string_lossy().to_string(),
        create_branch_script: "git switch -c".to_string(),
        default_branch: None,
        protected_branches: None,
        opaque_exec: OpaqueExecPolicy::Ask,
        home: None,
    };
    let git = MockGit::default();
    let factory = MockGitFactory::new();
    create_guard_service(&git, &factory).check(&input)
}

fn assert_verdicts(expected: GuardVerdict, commands: &[&str]) {
    let wrong: Vec<String> = commands
        .iter()
        .map(|c| (c, judge(c).verdict))
        .filter(|(_, verdict)| *verdict != expected)
        .map(|(c, verdict)| format!("{verdict:?}: {c:?}"))
        .collect();
    assert!(wrong.is_empty(), "expected {expected:?}, got {wrong:#?}");
}

#[test]
fn literal_path_outside_every_repo_is_allowed() {
    assert_verdicts(
        GuardVerdict::Allow,
        &[
            "L=@OUT@/x; mkdir -p $L",
            "L=@OUT@\ncat >> $L/log.md <<'EOF2'\nbody $L\nEOF2",
            "L=@OUT@; mkdir -p ${L}/a \"$L/b\" \"${L}\"/c",
            "L=\"@OUT@\"; touch $L/f",
            "L='@OUT@'; touch $L/f",
            "L=@OUT@ && mkdir -p $L && touch $L/f",
            "L=@OUT@; M=@OUT@/m\ncp a $L/f; cp a $M",
            "LOG_DIR=@OUT@; echo hi > \"$LOG_DIR/보고서.md\"",
            "L=@OUT@; echo '한글 $X' > \"${L}보고서.md\"",
            "L=@OUT@; rm -f $L/f || true; echo done | tee -a $L/f >/dev/null",
            "L=@OUT@; cargo test > $L/a.log 2>&1; cargo clippy | tee $L/b.log",
            "L=@OUT@; git -C $L commit -m x",
            "L=@OUT@; dd if=a of=$L/f",
        ],
    );
}

#[test]
fn literal_path_inside_the_protected_repo_is_blocked() {
    assert_verdicts(
        GuardVerdict::Block,
        &[
            "L=@REPO@/src; mkdir -p $L",
            "L=@REPO@; cat >> \"${L}/log.md\" <<'EOF2'\nbody\nEOF2",
            "L=@REPO@; git -C $L commit -m x",
            "L=@REPO@; rm -rf $L",
        ],
    );
}

#[test]
fn hooks_directory_behind_a_variable_is_blocked() {
    let out = judge("L=@REPO@/.git; rm $L/hooks/pre-commit");
    assert_eq!(out.verdict, GuardVerdict::Block);
    assert!(out.reason.unwrap().contains("[Hook Guard]"));
}

#[test]
fn a_variable_assigned_twice_asks() {
    assert_verdicts(
        GuardVerdict::Ask,
        &[
            "L=@OUT@; L=@REPO@; touch $L/f",
            "L=@OUT@ L=@REPO@; touch $L/f",
            "L=@REPO@; L=@OUT@; touch $L/f",
            "L=@OUT@; touch $L/f; L=@REPO@; touch $L/f",
        ],
    );
}

#[test]
fn an_unusual_variable_name_asks() {
    assert_verdicts(
        GuardVerdict::Ask,
        &[
            "RPROMPT=@OUT@; RPS1=@REPO@/.git/hooks; touch $RPROMPT/pre-commit",
            "USERNAME=@OUT@; touch $USERNAME/f",
            "UID=@OUT@\ntouch $UID/f",
            "_=@OUT@; touch $_/f",
            "SOME_NAME=@OUT@; touch $SOME_NAME/f",
        ],
    );
}

#[test]
fn syntax_outside_the_simple_form_asks() {
    assert_verdicts(
        GuardVerdict::Ask,
        &[
            "true; L=@OUT@; touch $L/f",
            "L=@OUT@ M=@OUT@/m; touch $L/f",
            "L=@OUT@; >/dev/null L=@REPO@; touch $L/f",
            "L=@OUT@; 2>&1 L=@REPO@; touch $L/f",
            "L=@OUT@; touch $L/f # note",
            "L=@OUT@; touch $L/f &",
            "L=@OUT@; rm $L/*.log",
            "L=@OUT@; echo x >| $L/f",
            "L=@OUT@; echo x &> $L/f",
            "L=@OUT@; echo x >&$L/f",
            "L=@OUT@; echo \"$(date)\" >> $L/f",
            "L=@OUT@; ./run.sh > $L/f",
            "L=@OUT@; cat > $L/f <<EOF\nbody\nEOF",
            "L=@OUT@; cat > $L/f <<-'E'\nbody\nE",
            "L=@OUT@; cat > $L/f <<'E'x\nbody\nE\nEx",
            "L=@OUT@; cat > $L/f <<'E'\nbody\nE ",
            "L=@OUT@; cat > $L/f <<'E' 'a\nb'\nbody\nE",
        ],
    );
}

#[test]
fn values_that_are_not_literal_paths_ask() {
    assert_verdicts(
        GuardVerdict::Ask,
        &[
            "mkdir -p $L",
            "touch $TMPDIR/f",
            "L=$(mktemp -d); touch $L/f",
            "L=`mktemp -d`; touch $L/f",
            "L=$TMPDIR/x; touch $L/f",
            "M=@OUT@; L=$M/x; touch $L/f",
            "L=@OUT@; L=$X; touch $L/f",
            "L=rel/dir; touch $L/f",
            "L=~/x; touch $L/f",
            "L=; touch $L/f",
            "L=@OUT@/*; touch $L/f",
            "L='@OUT@/a b'; touch $L/f",
            "L=@OUT@; L+=/../x; touch $L/f",
            "L=@OUT@; L+=/cat; touch $L/f",
            "L=(@OUT@ @REPO@); touch $L/f",
            "L=@OUT@; L[0]=@REPO@; touch $L/f",
        ],
    );
}

#[test]
fn assignments_that_may_not_have_run_ask() {
    assert_verdicts(
        GuardVerdict::Ask,
        &[
            "L=@REPO@; true && L=@OUT@; touch $L/f",
            "L=@REPO@; false || L=@OUT@; touch $L/f",
            "L=@REPO@; false &&\nL=@OUT@\ntouch $L/f",
            "L=@REPO@; true ||\n\n# note\nL=@OUT@\ntouch $L/f",
            "L=@OUT@; if true; then L=@REPO@; fi; touch $L/f",
            "L=@OUT@; ! L=@REPO@; touch $L/f",
            "case x in y) L=@OUT@;; esac; touch $L/f",
            "L=@REPO@; L=@OUT@ < /missing; touch $L/f",
        ],
    );
}

#[test]
fn assignments_that_do_not_reach_the_shell_ask() {
    assert_verdicts(
        GuardVerdict::Ask,
        &[
            "(L=@OUT@); touch $L/f",
            "L=@REPO@; (L=@OUT@; true); touch $L/f",
            "L=@REPO@; L=@OUT@ | cat; touch $L/f",
            "L=@REPO@; echo x | L=@OUT@; touch $L/f",
            "L=@REPO@; echo x |\nL=@OUT@\ntouch $L/f",
            "L=@REPO@; L=@OUT@ & touch $L/f",
            "L=@REPO@; L=@OUT@ && true & touch $L/f",
            "L=@OUT@ touch $L/f",
            "L=@OUT@ true; touch $L/f",
            "L=@REPO@; 'L=@OUT@'; touch $L/f",
            "L=@REPO@; L\\=@OUT@; touch $L/f",
            "touch $L/f; L=@OUT@",
            "L=@OUT@; bash -c 'touch $L/f'",
            "bash -c \"L=@OUT@; touch $L/f\"",
            "echo $(L=@OUT@); touch $L/f",
        ],
    );
}

#[test]
fn values_the_shell_may_rewrite_ask() {
    assert_verdicts(
        GuardVerdict::Ask,
        &[
            "L=@OUT@; unset L; touch $L/f",
            "L=@OUT@; read L < cfg; touch $L/f",
            "L=@OUT@; read -r L <<< @REPO@; touch $L/f",
            "L=@OUT@; export L=@REPO@; touch $L/f",
            "export L=@OUT@; touch $L/f",
            "L=@OUT@; command unset L; touch $L/f",
            "L=@OUT@; builtin unset L; touch $L/f",
            "L=@OUT@; printf -v L %s @REPO@; touch $L/f",
            "L=@OUT@; mapfile L < cfg; touch $L/f",
            "declare -n L=M; L=@OUT@; M=@REPO@; touch $L/f",
            "readonly L=@REPO@; L=@OUT@; touch $L/f",
            "L=@OUT@; ((L=1)); touch $L/f",
            "L=@OUT@; let L=1; touch $L/f",
            "L=@OUT@; echo $((L=1)); touch $L/f",
            "L=@OUT@; echo $[L=1]; touch $L/f",
            "L=@OUT@; echo \"$[L=1]\"; touch $L/f",
            "L=@OUT@; echo ${L::=@REPO@}; touch $L/f",
            "L=@OUT@; cat <<E\n$((L=1))\nE\ntouch $L/f",
            "L=@OUT@; echo x {L}>/dev/null; touch $L/f",
            "L=@OUT@; for L in a b; do touch $L/f; done",
            "L=@OUT@; for i in a b; do touch $L/f; L=@REPO@; done",
            "L=@OUT@; while touch $L/f; do L=@REPO@; done",
            "L=@OUT@; f() { L=@REPO@; }; f; touch $L/f",
            "L=@OUT@; function f { L=@REPO@; }; f; touch $L/f",
            "L=@OUT@; echo() { L=@REPO@; }; echo; touch $L/f",
            "IFS=p; L=@OUT@; touch $L/f",
            "PWD=@OUT@; cd @REPO@; touch $PWD/f",
        ],
    );
    let evaluated = judge("L=@OUT@; eval 'L=@REPO@'; touch $L/f");
    assert_ne!(evaluated.verdict, GuardVerdict::Allow);
}

#[test]
fn words_that_expand_to_something_else_ask() {
    assert_verdicts(
        GuardVerdict::Ask,
        &[
            "L=@OUT@; touch $LX/f",
            "L=@OUT@; touch $L\\\nX/f",
            "L=@OUT@; touch ${L%/*}/f",
            "L=@OUT@; touch ${L:-@REPO@}/f",
            "L=@OUT@; touch ${!L}/f",
            "L=@OUT@; touch $L:h/f",
            "L=@OUT@; touch \"$L[1]\"/f",
            "L=@OUT@; touch $L{a,b}",
            "L=@OUT@; touch {$L,@REPO@}/f",
            "L=@OUT@; touch ~$L/f",
            "L=@OUT@; touch $L/$X/f",
            "L=@OUT@; touch $L/$(cat name)",
            "L=@OUT@; touch $L/../f",
            "L=@OUT@/..; touch $L/f",
            "L=@OUT@; touch $L/'..'/f",
        ],
    );
}

#[test]
fn a_dollar_sign_in_single_quotes_is_not_a_variable() {
    assert_verdicts(
        GuardVerdict::Block,
        &["L=@OUT@; touch '$L/f'", "L=@OUT@; touch \\$L/f"],
    );
}

#[test]
fn programs_and_wrapped_commands_behind_a_variable_ask() {
    assert_verdicts(
        GuardVerdict::Ask,
        &[
            "P=@OUT@/run.sh; $P",
            "P=@OUT@/run.sh; sudo $P",
            "L=@OUT@; echo ../x | xargs -I x touch $L/x",
        ],
    );
}

#[test]
fn relative_targets_after_a_cd_through_a_variable_ask() {
    assert_verdicts(
        GuardVerdict::Ask,
        &[
            "L=@OUT@ || cd $L && touch f",
            "L=@OUT@/missing; cd $L; touch f",
            "L=@OUT@; cd $L && touch f",
            "L=@OUT@; cd /; touch $L/f",
            "L=@REPO@; cd $L && git commit -m x",
        ],
    );
}

#[test]
fn non_ascii_text_touching_a_variable_name_asks() {
    assert_verdicts(
        GuardVerdict::Ask,
        &[
            "L=@OUT@/x; echo hi > \"$L보고서.md\"",
            "L=@OUT@/x; echo hi > $L보고서.md",
            "L=@OUT@/x; rm -rf $L로그.git",
            "L=@OUT@/x; echo x > $L로그.git/hooks/pre-commit",
            "L=@OUT@/x; touch \"$Lé\"",
        ],
    );
}

#[test]
fn heredoc_bodies_do_not_make_a_conditional_assignment_certain() {
    assert_verdicts(
        GuardVerdict::Ask,
        &[
            "L=@REPO@; false && cat <<E &&\n$(date)\nE\nL=@OUT@\ntouch $L/f",
            "L=@REPO@; true || cat <<E ||\n$(date)\nE\nL=@OUT@\ntouch $L/f",
            "L=@REPO@; cat <<E |\n$(date)\nE\nL=@OUT@\ntouch $L/f",
            "L=@REPO@; false && cat <<'E' &&\nbody\nE\nL=@OUT@\ntouch $L/f",
        ],
    );
}

#[test]
fn an_assignment_in_a_heredoc_body_of_an_earlier_command_asks() {
    assert_verdicts(
        GuardVerdict::Ask,
        &[
            "L=@OUT@; : <<E; touch $L; true\n$((L=5))\nE",
            "L=@OUT@; : <<E && touch $L\n${L::=5}\nE",
        ],
    );
}

#[test]
fn assigning_a_variable_the_shell_evaluates_asks() {
    assert_verdicts(
        GuardVerdict::Ask,
        &[
            "L=@OUT@; OPTIND=L=5; touch $L",
            "L=@OUT@; HISTSIZE=L=5; touch $L",
            "L=@OUT@; SECONDS=L=5; touch $L",
            "L=@OUT@; RANDOM=L=5; touch $L",
            "OPTIND=L=5 L=@OUT@; touch $L",
        ],
    );
}

#[test]
fn assigning_one_of_a_tied_pair_asks() {
    assert_verdicts(
        GuardVerdict::Ask,
        &[
            "manpath=@OUT@; MANPATH=@REPO@; touch $manpath/f",
            "MANPATH=@OUT@; manpath=@REPO@; touch $MANPATH/f",
            "manpath=@OUT@; MANPATH=@REPO@/.git/hooks; touch $manpath/f",
            "path=@OUT@; PATH=@REPO@; touch $path/f",
            "fpath=@OUT@; FPATH=@REPO@; touch $fpath/f",
            "cdpath=@OUT@; CDPATH=@REPO@; touch $cdpath/f",
            "mailpath=@OUT@; MAILPATH=@REPO@; touch $mailpath/f",
            "module_path=@OUT@; MODULE_PATH=@REPO@; touch $module_path/f",
            "fignore=@OUT@; FIGNORE=@REPO@; touch $fignore/f",
            "psvar=@OUT@; PSVAR=@REPO@; touch $psvar/f",
            "watch=@OUT@; WATCH=@REPO@; touch $watch/f",
            "PS1=@OUT@; PROMPT=@REPO@; touch $PS1/f",
            "prompt=@OUT@; PS1=@REPO@; touch $prompt/f",
            "PROMPT4=@OUT@; PS4=@REPO@; touch $PROMPT4/f",
        ],
    );
}

#[test]
fn an_assignment_with_a_descriptor_redirection_asks() {
    assert_verdicts(
        GuardVerdict::Ask,
        &[
            "L=@REPO@/.git/hooks; L=@OUT@ 2>&9; touch $L/pre-commit",
            "L=@REPO@; L=@OUT@ <&9; touch $L/f",
            "L=@OUT@ 2>&9; touch $L/f",
        ],
    );
}

#[test]
fn arithmetic_in_a_subscript_asks() {
    assert_verdicts(
        GuardVerdict::Ask,
        &[
            "L=@OUT@; X=abc; : $X[L=5]; touch $L",
            "L=@OUT@; : \"$X[L=5]\"; touch $L",
            "L=@OUT@; : ${X}[L=5]; touch $L",
        ],
    );
}

#[test]
fn line_continuations_and_carriage_returns_ask() {
    assert_verdicts(
        GuardVerdict::Ask,
        &[
            "L=@OUT@; : $\\\n[L=5]; touch $L",
            "L=@OUT@; : $\\\n((L=5)); touch $L",
            "L=@REPO@; \rL=@OUT@; touch $L/f",
            "L=@OUT@;\r\ntouch $L/f",
        ],
    );
}

#[test]
fn an_unterminated_command_line_keeps_variables_unknown() {
    assert_verdicts(GuardVerdict::Ask, &["L=@OUT@; touch $L/f; echo 'x"]);
}

/// Runs `command` in a scratch repository and reports whether it changed it.
fn shell_writes_to_repo(shell: &[&str], command: &str) -> Option<bool> {
    let repo = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(repo.path().join(".git/hooks")).unwrap();
    let out = tempfile::tempdir().unwrap();
    let command = command
        .replace("@OUT@", &out.path().to_string_lossy())
        .replace("@REPO@", &repo.path().to_string_lossy());
    std::process::Command::new(shell[0])
        .args(&shell[1..])
        .arg(command)
        .current_dir(repo.path())
        .env("LC_ALL", "C.UTF-8")
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    let count = |dir: &std::path::Path| std::fs::read_dir(dir).unwrap().count();
    Some(count(repo.path()) != 1 || count(&repo.path().join(".git/hooks")) != 0)
}

#[test]
fn commands_allowed_near_a_reference_leave_the_repo_alone_in_real_shells() {
    let affixes = [
        "",
        "/",
        "/f",
        "보고서",
        "f",
        "_",
        "1",
        ".f",
        "-f",
        ",f",
        ":h",
        ":f",
        "=f",
        "%f",
        "@",
        "+",
        "[1]",
        "[L=5]",
        "{a,b}",
        "~",
        "^",
        "#",
        "!",
        "\r",
        "\\\n",
        "$L",
        "/..",
        "''",
        "\"\"",
        "'/f'",
        "$M",
    ];
    let mut allowed = 0;
    for reference in ["$L", "${L}"] {
        for affix in affixes {
            for word in [
                format!("{reference}{affix}"),
                format!("\"{reference}{affix}\""),
                format!("{affix}{reference}"),
            ] {
                for command in [
                    format!("L=@OUT@/x; M=@OUT@; touch {word}"),
                    format!("L=@OUT@/x\nM=@OUT@\ncat > {word} <<'E' && true\n$((L=5)) 본문\nE\n"),
                ] {
                    if judge(&command).verdict != GuardVerdict::Allow {
                        continue;
                    }
                    allowed += 1;
                    for shell in [&["bash", "--norc", "-c"][..], &["zsh", "-f", "-c"][..]] {
                        assert_ne!(
                            shell_writes_to_repo(shell, &command),
                            Some(true),
                            "{shell:?} {command:?}"
                        );
                    }
                }
            }
        }
    }
    assert!(allowed > 0);
}
