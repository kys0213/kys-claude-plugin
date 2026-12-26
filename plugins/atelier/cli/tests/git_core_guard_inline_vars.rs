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
            "L=@OUT@ M=@OUT@/m; cp a $L/f; cp a $M",
            "L=@OUT@; cargo test > $L/a.log 2>&1; cargo clippy | tee $L/b.log",
            "L=@OUT@; cd /; touch $L/f",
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
fn the_last_unconditional_assignment_wins() {
    assert_verdicts(
        GuardVerdict::Block,
        &[
            "L=@OUT@; L=@REPO@; touch $L/f",
            "L=@OUT@ L=@REPO@; touch $L/f",
        ],
    );
    assert_verdicts(
        GuardVerdict::Allow,
        &["L=@REPO@; L=@OUT@; touch $L/f", "L=$X; L=@OUT@; touch $L/f"],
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
            "L=@REPO@; cd $L && git commit -m x",
        ],
    );
}

#[test]
fn an_unterminated_command_line_keeps_variables_unknown() {
    assert_verdicts(GuardVerdict::Ask, &["L=@OUT@; touch $L/f; echo 'x"]);
}
