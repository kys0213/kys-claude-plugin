//! Replaces variables that a command line assigns itself with their values.
//! The whole line must fit a small grammar that bash and zsh read alike:
//! literal path assignments first, then plain commands that assign nothing.
//! Anything outside the grammar yields `None`, and no variable is replaced.

use std::collections::{BTreeMap, VecDeque};

/// Longer names are listed one by one because shells give meaning to many:
/// zsh ties `RPS1` to `RPROMPT` and `manpath` to `MANPATH`, and evaluates a
/// value given to `HISTSIZE`. No single letter is special in bash or zsh.
const LONG_NAMES: &[&str] = &[
    "DIR", "LOG", "LOG_DIR", "OUT", "OUT_DIR", "TMP", "WORK", "WORK_DIR",
];

/// Commands that can't assign a shell variable or run a command that does.
/// `cd` is absent because targets after a skipped or failed `cd` land
/// elsewhere; `printf` and `exit` because zsh evaluates their arguments as
/// arithmetic, which can assign.
const COMMANDS: &[&str] = &[
    ":", "true", "false", "echo", "pwd", "cat", "ls", "head", "tail", "wc", "grep", "rg", "sort",
    "uniq", "cut", "tr", "diff", "jq", "date", "sleep", "basename", "dirname", "du", "sed", "awk",
    "rm", "rmdir", "touch", "mkdir", "truncate", "tee", "mv", "chmod", "cp", "install", "ln", "dd",
    "patch", "tar", "unzip", "curl", "wget", "rsync", "git", "gh", "cargo", "npm", "pnpm", "yarn",
    "npx", "make", "go",
];

pub(super) fn substitute(command: &str) -> Option<String> {
    if command
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\n' | '\t'))
    {
        return None;
    }
    let mut scanner = Scanner {
        chars: command.chars().collect(),
        pos: 0,
        out: String::with_capacity(command.len()),
        vars: BTreeMap::new(),
        heredocs: VecDeque::new(),
    };
    scanner.assignments()?;
    if scanner.vars.is_empty() {
        return None;
    }
    scanner.commands()?;
    Some(scanner.out)
}

struct Scanner {
    chars: Vec<char>,
    pos: usize,
    /// The command line read so far, with references replaced.
    out: String,
    vars: BTreeMap<String, String>,
    /// Delimiters of the heredocs opened on the current line.
    heredocs: VecDeque<String>,
}

#[derive(Default)]
struct Word {
    /// The word as the command receives it.
    text: String,
    quoted: bool,
    has_reference: bool,
}

impl Scanner {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn copy(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        self.out.push(c);
        Some(c)
    }

    fn copy_if(&mut self, expected: char) -> bool {
        let matches = self.peek() == Some(expected);
        if matches {
            self.copy();
        }
        matches
    }

    fn copy_while(&mut self, accepts: impl Fn(char) -> bool) -> String {
        let mut copied = String::new();
        while let Some(c) = self.peek().filter(|c| accepts(*c)) {
            self.copy();
            copied.push(c);
        }
        copied
    }

    fn at_word_end(&self) -> bool {
        self.peek().is_none_or(is_word_end)
    }

    fn assignments(&mut self) -> Option<()> {
        loop {
            self.copy_while(|c| matches!(c, ' ' | '\t' | '\n'));
            let name: String = self.chars[self.pos..]
                .iter()
                .take_while(|c| is_name_char(**c))
                .collect();
            if self.chars.get(self.pos + name.len()) != Some(&'=') {
                return Some(());
            }
            if !is_plain_variable(&name) || self.vars.contains_key(&name) {
                return None;
            }
            self.copy_while(|c| c != '=');
            self.copy();
            let value = self.assigned_path()?;
            self.vars.insert(name, value);
            self.copy_while(is_blank);
            match self.copy() {
                None | Some(';' | '\n') => {}
                Some('&') if self.copy_if('&') => {}
                _ => return None,
            }
        }
    }

    fn assigned_path(&mut self) -> Option<String> {
        let quote = self.peek().filter(|c| matches!(c, '\'' | '"'));
        if quote.is_some() {
            self.copy();
        }
        let value = self.copy_while(|c| c.is_ascii_alphanumeric() || "/._-+@".contains(c));
        if quote.is_some_and(|q| !self.copy_if(q)) || !self.at_word_end() {
            return None;
        }
        (value.starts_with('/') && !value.contains("..")).then_some(value)
    }

    fn commands(&mut self) -> Option<()> {
        let mut has_command = false;
        let mut redirected = false;
        let mut needs_target = false;
        while let Some(c) = self.peek() {
            if needs_target && matches!(c, '\n' | ';' | '&' | '|' | '<' | '>') {
                return None;
            }
            match c {
                ' ' | '\t' => {
                    self.copy();
                }
                '\n' | ';' | '&' | '|' => {
                    if !has_command && (redirected || c != '\n') {
                        return None;
                    }
                    self.separator(c)?;
                    has_command = false;
                    redirected = false;
                }
                '<' | '>' => {
                    needs_target = self.redirection(c)?;
                    redirected = true;
                }
                _ => {
                    let word = self.word()?;
                    if needs_target {
                        needs_target = false;
                    } else if !has_command {
                        let known = COMMANDS.contains(&word.text.as_str());
                        if word.quoted || word.has_reference || !known {
                            return None;
                        }
                        has_command = true;
                    }
                }
            }
        }
        let complete = !needs_target && self.heredocs.is_empty() && (has_command || !redirected);
        complete.then_some(())
    }

    fn separator(&mut self, c: char) -> Option<()> {
        self.copy();
        match c {
            '\n' => return self.heredoc_bodies(),
            '&' if !self.copy_if('&') => return None,
            '|' => {
                self.copy_if('|');
            }
            _ => {}
        }
        Some(())
    }

    /// Returns whether a file name must follow.
    fn redirection(&mut self, c: char) -> Option<bool> {
        self.copy();
        if c == '<' && self.copy_if('<') {
            self.heredoc_delimiter()?;
            return Some(false);
        }
        if c == '>' && self.copy_if('&') {
            let descriptor = self.copy_while(|c| c.is_ascii_digit());
            return (!descriptor.is_empty() && self.at_word_end()).then_some(false);
        }
        if c == '>' {
            self.copy_if('>');
        }
        Some(true)
    }

    /// Only a quoted delimiter, which keeps the shell from expanding the body.
    fn heredoc_delimiter(&mut self) -> Option<()> {
        self.copy_while(is_blank);
        let quote = self.copy().filter(|c| matches!(c, '\'' | '"'))?;
        let delimiter = self.copy_while(is_name_char);
        if delimiter.is_empty() || !self.copy_if(quote) || !self.at_word_end() {
            return None;
        }
        self.heredocs.push_back(delimiter);
        Some(())
    }

    fn heredoc_bodies(&mut self) -> Option<()> {
        while let Some(delimiter) = self.heredocs.pop_front() {
            loop {
                let line = self.copy_while(|c| c != '\n');
                let ended = self.copy().is_none();
                if line == delimiter {
                    break;
                }
                if ended {
                    return None;
                }
            }
        }
        Some(())
    }

    fn word(&mut self) -> Option<Word> {
        let mut word = Word::default();
        while let Some(c) = self.peek().filter(|c| !is_word_end(*c)) {
            match c {
                '\'' | '"' => {
                    self.copy();
                    word.quoted = true;
                    self.quoted(c, &mut word)?;
                }
                '$' => self.reference(&mut word)?,
                // zsh replaces `=name` with the path of the command `name`.
                '=' if word.text.is_empty() => return None,
                c if c.is_ascii_alphanumeric() || "_./,:=+@%-".contains(c) => {
                    self.copy();
                    word.text.push(c);
                }
                _ => return None,
            }
        }
        // Dropping `..` textually is wrong when what precedes it is a symlink.
        (!word.has_reference || !word.text.contains("..")).then_some(word)
    }

    fn quoted(&mut self, quote: char, word: &mut Word) -> Option<()> {
        loop {
            match self.peek()? {
                c if c == quote => {
                    self.copy();
                    return Some(());
                }
                '\n' if !self.heredocs.is_empty() => return None,
                '$' if quote == '"' => self.reference(word)?,
                '\\' | '`' if quote == '"' => return None,
                c => {
                    self.copy();
                    word.text.push(c);
                }
            }
        }
    }

    fn reference(&mut self, word: &mut Word) -> Option<()> {
        self.pos += 1;
        let braced = self.peek() == Some('{');
        self.pos += usize::from(braced);
        let start = self.pos;
        while self.peek().is_some_and(is_name_char) {
            self.pos += 1;
        }
        let name: String = self.chars[start..self.pos].iter().collect();
        let value = self.vars.get(&name)?;
        if braced && self.peek() != Some('}') {
            return None;
        }
        self.pos += usize::from(braced);
        // What follows a bare name can join it: zsh takes non-ASCII letters
        // into the name, and `[…]` or `:h` as part of the expansion.
        let ends = match self.peek() {
            None => true,
            Some(c) if braced => !matches!(c, '[' | ':'),
            Some(c) => matches!(c, '/' | '"') || is_word_end(c),
        };
        if !ends {
            return None;
        }
        self.out.push_str(value);
        word.text.push_str(value);
        word.has_reference = true;
        Some(())
    }
}

fn is_blank(c: char) -> bool {
    matches!(c, ' ' | '\t')
}

fn is_word_end(c: char) -> bool {
    is_blank(c) || matches!(c, '\n' | ';' | '&' | '|' | '<' | '>')
}

fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn is_plain_variable(name: &str) -> bool {
    matches!(name.as_bytes(), [c] if c.is_ascii_alphabetic()) || LONG_NAMES.contains(&name)
}
