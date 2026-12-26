//! Variables whose value is certain at one point of a command line: assigned a
//! literal absolute path by a command that surely ran in the current shell.
//! The first construct that could change a variable some other way ends the
//! tracking, so an unknown construct leaves targets unresolved.

use std::collections::BTreeMap;

use super::args::{assignment, program_name};
use super::lexer::{Sep, Word};

/// Commands that run outside the shell process, or builtins that set no
/// variable a caller can name. Wrappers that may run a builtin (`command`,
/// `time`) or rewrite their arguments (`xargs`, `find -exec`) are left out, as
/// is `printf`: bash has `printf -v`, and zsh evaluates `%d` arguments as
/// arithmetic, which can assign.
const LEAVES_VARIABLES: &[&str] = &[
    ":", "true", "false", "echo", "exit", "cd", "pwd", "cat", "ls", "head", "tail", "wc", "grep",
    "rg", "sort", "uniq", "cut", "tr", "diff", "jq", "date", "sleep", "basename", "dirname",
    "stat", "du", "sed", "awk", "gawk", "rm", "rmdir", "touch", "mkdir", "truncate", "tee", "mv",
    "chmod", "cp", "install", "ln", "dd", "patch", "tar", "unzip", "curl", "wget", "rsync", "git",
    "gh", "cargo", "npm", "pnpm", "yarn", "npx", "make", "go",
];

/// Names the shell itself writes, types as numbers or refuses to assign.
const SHELL_MANAGED: &[&str] = &[
    "_",
    "ARGC",
    "COLUMNS",
    "DIRSTACK",
    "EGID",
    "EPOCHREALTIME",
    "EPOCHSECONDS",
    "ERRNO",
    "EUID",
    "FUNCNAME",
    "FUNCNEST",
    "GID",
    "GROUPS",
    "HISTCMD",
    "HISTSIZE",
    "KEYTIMEOUT",
    "LINENO",
    "LINES",
    "LISTMAX",
    "MAILCHECK",
    "OLDPWD",
    "OPTARG",
    "OPTIND",
    "PIPESTATUS",
    "PPID",
    "PWD",
    "RANDOM",
    "REPLY",
    "SAVEHIST",
    "SECONDS",
    "SHELLOPTS",
    "SHLVL",
    "SRANDOM",
    "TMOUT",
    "TTYIDLE",
    "UID",
    "USERNAME",
    "argv",
    "dirstack",
    "pipestatus",
    "status",
];

#[derive(Default)]
pub(super) struct Vars {
    known: BTreeMap<String, String>,
    sealed: bool,
    /// The current command follows `&&`, `||` or `|`.
    chained: bool,
    /// The current command is empty, as between an operator and a newline.
    idle: bool,
    /// The current command is a `cd`. Its target stays unresolved: when the
    /// `cd` fails or is skipped, later relative targets land elsewhere.
    changes_dir: bool,
    /// Assignments the current command makes if it runs in this shell.
    pending: Vec<(String, String)>,
}

impl Vars {
    pub(super) fn sealed() -> Vars {
        Vars {
            sealed: true,
            ..Vars::default()
        }
    }

    pub(super) fn seal(&mut self) {
        self.sealed = true;
        self.known.clear();
        self.pending.clear();
    }

    /// Accounts for a command about to run; call before expanding its words.
    pub(super) fn enter(&mut self, words: &[Word], targets: &[&Word]) {
        self.idle = words.is_empty() && targets.is_empty();
        self.pending.clear();
        if self.sealed {
            return;
        }
        let assigns = words
            .iter()
            .take_while(|w| assigned_name(w).is_some())
            .count();
        let (assigns, command) = words.split_at(assigns);
        let rewrites = words
            .iter()
            .chain(targets.iter().copied())
            .any(|w| w.may_assign)
            || assigns.iter().any(|w| assigned_name(w) == Some("IFS"))
            || command.first().is_some_and(|w| !leaves_variables(w))
            || command.iter().any(is_fd_variable);
        if rewrites {
            self.seal();
            return;
        }
        self.changes_dir = command.first().is_some_and(|w| program_name(w) == "cd");
        for word in assigns {
            let Some((name, value)) = assignment(word) else {
                continue;
            };
            self.known.remove(&name);
            self.pending.retain(|(n, _)| *n != name);
            let certain = command.is_empty()
                && targets.is_empty()
                && word.dyn_at.is_none()
                && is_literal_path(&value)
                && !SHELL_MANAGED.contains(&name.as_str())
                && !name.starts_with("BASH");
            if certain {
                self.pending.push((name, value));
            }
        }
    }

    /// Accounts for the command just analyzed ending at `sep`.
    pub(super) fn leave(&mut self, sep: Sep) {
        let pending = std::mem::take(&mut self.pending);
        match sep {
            Sep::Amp | Sep::LParen | Sep::RParen => self.seal(),
            Sep::Pipe => self.chained = true,
            Sep::Seq | Sep::And | Sep::Or => {
                if !self.chained {
                    self.known.extend(pending);
                }
                self.chained = sep != Sep::Seq || (self.chained && self.idle);
            }
        }
    }

    /// Replaces the variables in `word` when every dynamic part of it is a
    /// known variable. A result with `..` stays unresolved: dropping the
    /// component textually is wrong when the path before it is a symlink.
    pub(super) fn expand(&self, word: &mut Word) {
        if self.changes_dir
            || self.known.is_empty()
            || word.params.is_empty()
            || word.other_dyn
            || word.tilde
        {
            return;
        }
        let mut text = String::with_capacity(word.text.len());
        let mut copied = 0;
        for param in &word.params {
            let Some(value) = self.known.get(&param.name) else {
                return;
            };
            text.push_str(&word.text[copied..param.start]);
            text.push_str(value);
            copied = param.end;
        }
        text.push_str(&word.text[copied..]);
        if has_parent_component(&text) {
            return;
        }
        word.text = text;
        word.dyn_at = None;
        word.params.clear();
    }
}

/// The variable `word` assigns. A quoted name makes it a command instead.
fn assigned_name(word: &Word) -> Option<&str> {
    assignment(word)?;
    let (name, _) = word.text.split_once('=')?;
    word.quoted_from
        .is_none_or(|at| at > name.len())
        .then_some(name)
}

fn leaves_variables(program: &Word) -> bool {
    program.dyn_at.is_none()
        && !program.text.contains('=')
        && (program.text.contains('/') || LEAVES_VARIABLES.contains(&program.text.as_str()))
}

/// `{name}` before a redirection stores the opened descriptor in `name`.
fn is_fd_variable(word: &Word) -> bool {
    !word.quoted && word.text.starts_with('{') && word.text.ends_with('}')
}

/// Only characters that no shell splits, globs or expands again.
fn is_literal_path(value: &str) -> bool {
    value.starts_with('/')
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "/._-+@".contains(c))
        && !has_parent_component(value)
}

fn has_parent_component(text: &str) -> bool {
    text.split('/').any(|part| part == "..")
}
