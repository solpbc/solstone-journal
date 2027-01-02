// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What's on every drive for whoever gets things back by hand, with nothing but
//! the recovery key and the official `age`.
//!
//! Its sentences are the journal's messages. What's typed is the same in every
//! language, and so is whatever a sentence has in quotation marks: a file, a
//! command, or what a program says.

use std::fmt::Write as _;
use std::path::Path;

use solstone_core_journal_config::read_configured_language;
use solstone_core_window_catalog::{ENGLISH, text};

/// Longer lines don't fit in a window that doesn't wrap them.
const WIDTH: usize = 79;

enum Bit {
    Heading(&'static str),
    Say(&'static str),
    /// It has a number of its own, and everything in it is further in.
    Step(&'static str),
    InStep(&'static str),
    Type(&'static str),
    /// A file or folder, and what it is.
    Name(&'static str, &'static str),
    Show(&'static str),
}

use Bit::{Heading, InStep, Name, Say, Show, Step, Type};

const ALL: &[Bit] = &[
    Say("what"),
    Say("inside"),
    Say("needs"),
    Say("key.only.there"),
    Say("leave.alone"),
    Heading("everything.back"),
    Say("get.solstone"),
    Say("backup.first"),
    Say("with.solstone"),
    Heading("without.solstone"),
    Say("get.program"),
    Say("trust"),
    Say("terminal"),
    Say("windows"),
    Say("names.alike"),
    Say("parts"),
    Say("how.to.type"),
    Say("version"),
    Type("age --version"),
    Heading("part.one"),
    Step("go.there"),
    Step("new.folder"),
    Type(
        // What programs say is in English then, like the words quoted here.
        r#"export LC_MESSAGES=C
out="$HOME/recovered"
umask 077
mkdir "$out""#,
    ),
    InStep("new.folder.other"),
    Step("key"),
    Type(
        r#"printf 'recovery key: '; read -rs key; echo
key=$(printf %s "$key" | tr a-z A-Z | tr -cd 0-9A-Z | tr OIL 011)
echo "${#key} characters""#,
    ),
    InStep("key.length"),
    Step("passphrase"),
    Type(r#"printf 'solstone archive trial 1\n%s\n' "$key" | sha256sum"#),
    InStep("passphrase.shown"),
    Step("list"),
    Type(
        r#"for list in keys/*.age; do
  age -d -o "$out/keys.txt" "$list" && break
done"#,
    ),
    InStep("list.worked"),
    InStep("list.open"),
    Step("names"),
    Type(r#"age -d -o "$out/names.txt" names.age"#),
    Step("passwords"),
    Type(
        r#"for password in passwords/*.age; do
  to="$out/$(basename "$password" .age)"
  mkdir -p "$to"
  age -d "$password" | head -n 1 > "$to/password.txt"
done"#,
    ),
    InStep("passwords.wrong"),
    // Whoever does the rest in this window could read the key and the
    // passphrase there.
    Step("close"),
    Heading("part.two"),
    Step("again.there"),
    Type(
        r#"export LC_MESSAGES=C
out="$HOME/recovered"
umask 077"#,
    ),
    Step("whose"),
    // A piece says itself whose it is, at its start.
    Type(
        r#"find pieces -name '[0-9a-f]*.age' | sort | while read -r piece; do
  first=$(age -d -i "$out/keys.txt" "$piece" | head -c 65536 |
    tar -tf - | head -n 1)
  echo "$piece $first"
done 2> /dev/null > "$out/pieces.txt""#,
    ),
    Step("unpack"),
    Type(
        r#"unpack() {
  while read -r piece rest; do
    age -d -i "$out/keys.txt" -o "$out/piece.tar" "$piece" &&
      tar -xpf "$out/piece.tar" -C "$out" ||
      echo "not everything came out of $piece"
  done
}"#,
    ),
    Step("lists"),
    Type(
        r#"grep '^[^ ]* [0-9a-f]*/list/' "$out/pieces.txt" | unpack
grep -oH '"name":"[^"]*"' "$out"/*/list/1/bundle.json"#,
    ),
    InStep("lists.newer"),
    Step("pieces"),
    Type(r#"unpack < "$out/pieces.txt""#),
    InStep("pieces.one"),
    Type(r#"grep ' LONG-NAME/' "$out/pieces.txt" | unpack"#),
    InStep("pieces.few"),
    InStep("pieces.full"),
    InStep("pieces.names"),
    InStep("pieces.damaged"),
    InStep("pieces.all"),
    Step("big.files"),
    Type(
        r#"cd "$out"
find . -mindepth 3 -maxdepth 3 -path '*/parts/*' | while read -r parts; do
  file="${parts%/parts/*}/$(cat "$parts/path")"
  mkdir -p "$(dirname "$file")"
  cat "$parts"/*-of-* > "$file" && touch -r "$parts/path" "$file"
done"#,
    ),
    InStep("big.files.size"),
    Step("remove.keys"),
    Type(r#"rm "$out/keys.txt" "$out/piece.tar" "$out/pieces.txt""#),
    Say("keep"),
    Heading("what.you.get"),
    Say("folders"),
    Name("files", "folders.files"),
    Name("again", "folders.again"),
    Name("parts", "folders.parts"),
    Name("list", "folders.list"),
    Say("password.file"),
    Heading("example"),
    Say("example.key"),
    Show(
        "0123 4567 89AB CDEF GHJK MNPQ RSTV WXYZ
0123 4567 89AB CDEF GHJK MNPQ RSTV WXYZ",
    ),
    Say("example.gives"),
    Show("6028d0f2b72a3135de3be7ad9944736b7ce6db59dbe1d52daf5702662833be8a"),
];

/// The whole text in the journal's language, and then in English for anyone who
/// helps.
pub fn by_hand(journal: &Path) -> String {
    let own = read_configured_language(journal).unwrap_or(ENGLISH);
    in_both(&in_one(own), &in_one(ENGLISH))
}

fn in_both(own: &str, english: &str) -> String {
    if own == english {
        return english.to_owned();
    }
    let below = say(ENGLISH, "english.below");
    let line = "=".repeat(WIDTH);
    format!("{below}\n\n{own}\n\n{line}\n\n{english}")
}

fn say(locale: &str, id: &str) -> String {
    text(locale, &format!("journal.window.archive.by.hand.{id}"))
}

fn in_one(locale: &str) -> String {
    let mut out = String::new();
    let mut steps = 0;
    let mut before = None;
    for bit in ALL {
        // Names of files are one list.
        let is_list = matches!(bit, Name(..));
        if before.is_some_and(|before| !(before && is_list)) {
            out.push('\n');
        }
        before = Some(is_list);
        let mut put = |id: &str, first: &str, margin: usize| {
            let kept = say(ENGLISH, id);
            fold(&say(locale, id), &kept, first, margin, &mut out);
        };
        match bit {
            Heading(id) => {
                let heading = say(locale, id);
                let line = "=".repeat(heading.chars().map(width).sum());
                let _ = writeln!(out, "\n{heading}\n{line}");
            }
            Say(id) => put(id, "", 0),
            Step(id) => {
                steps += 1;
                put(id, &format!("{steps}. "), 3);
            }
            InStep(id) => put(id, "", 3),
            Name(name, id) => put(id, &format!("  {name:<8}"), 10),
            Type(lines) => further_in(lines, 5, &mut out),
            Show(lines) => further_in(lines, 2, &mut out),
        }
    }
    out
}

fn further_in(lines: &str, margin: usize, out: &mut String) {
    for line in lines.lines() {
        let _ = writeln!(out, "{:margin$}{line}", "");
    }
}

/// What's in quotation marks in English.
fn quoted(english: &str) -> impl Iterator<Item = &str> {
    english.split('"').skip(1).step_by(2)
}

/// Ideographs are twice as wide as letters.
fn width(letter: char) -> usize {
    1 + usize::from(letter >= '\u{2e80}')
}

/// Writes a sentence in lines that aren't too long, and never breaks one inside
/// of something that can be typed.
fn fold(text: &str, english: &str, first: &str, margin: usize, out: &mut String) {
    const HARD: &str = "\u{a0}";
    let mut text = text.to_owned();
    for whole in quoted(english).filter(|whole| whole.contains(' ')) {
        text = text.replace(whole, &whole.replace(' ', HARD));
    }
    let _ = write!(out, "{first:margin$}");
    let mut at = margin;
    // Languages that don't put spaces between words have these.
    for part in text.split_inclusive([' ', '、', '。', '，', '；', '：']) {
        let long = part.trim_end().chars().map(width).sum::<usize>();
        if at > margin && at + long > WIDTH {
            out.truncate(out.trim_end_matches(' ').len());
            let _ = write!(out, "\n{:margin$}", "");
            at = margin;
        }
        out.push_str(&part.replace(HARD, " "));
        at += part.chars().map(width).sum::<usize>();
    }
    out.push('\n');
}

#[cfg(test)]
mod tests {
    use solstone_core_window_catalog::packaged_locales;

    use super::*;

    fn ids() -> impl Iterator<Item = &'static str> {
        ALL.iter().filter_map(|bit| match bit {
            Heading(id) | Say(id) | Step(id) | InStep(id) | Name(_, id) => Some(*id),
            Type(_) | Show(_) => None,
        })
    }

    /// Somebody types these, or compares them with what's on the screen. The
    /// numbers are of steps, or of what has to be counted.
    #[test]
    fn what_is_quoted_stays_the_same_in_every_language() {
        fn numbers(text: &str) -> impl Iterator<Item = &str> {
            let all = text.split(|letter: char| !letter.is_ascii_digit());
            all.filter(|number| !number.is_empty())
        }
        for locale in packaged_locales() {
            for id in ids().chain(["english.below"]) {
                let (english, own) = (say(ENGLISH, id), say(locale, id));
                for whole in quoted(&english) {
                    let whole = format!("\"{whole}\"");
                    assert!(
                        own.contains(&whole),
                        "{locale} {id}: {whole} isn't in {own}"
                    );
                }
                for number in numbers(&english) {
                    let is_there = numbers(&own).any(|other| other == number);
                    assert!(is_there, "{locale} {id}: {number} isn't in {own}");
                }
                assert!(
                    !own.contains(['\u{2068}', '\u{2069}', '\n']),
                    "{locale} {id}"
                );
            }
        }
    }

    #[test]
    fn every_command_is_there_as_it_is_typed() {
        for locale in packaged_locales() {
            let text = in_one(locale);
            for bit in ALL {
                let (Type(lines) | Show(lines)) = bit else {
                    continue;
                };
                for line in lines.lines() {
                    let is_it = |there: &str| there.trim_start() == line.trim_start();
                    assert!(text.lines().any(is_it), "{locale}: {line}");
                }
            }
        }
    }

    #[test]
    fn lines_are_folded_where_nothing_is_typed() {
        let folded = |text: &str, english: &str| {
            let mut out = String::new();
            fold(text, english, "1. ", 3, &mut out);
            out
        };
        let long = "a ".repeat(36) + "\"cd /mnt/c/x\" b";
        let lines = folded(&long, &long);
        let lines: Vec<_> = lines.lines().collect();
        assert_eq!(
            lines,
            [
                &*format!("1. {}", "a ".repeat(36).trim_end()),
                "   \"cd /mnt/c/x\" b"
            ]
        );
        // Without spaces, it goes on after a comma.
        let wide = "字".repeat(30) + "、" + &"字".repeat(10) + "。";
        let wide = folded(&wide, "");
        assert_eq!(wide.lines().count(), 2);
        assert!(
            wide.lines()
                .all(|line| line.chars().map(width).sum::<usize>() <= WIDTH)
        );
    }

    /// Nobody here reads all of them, and English is what helps then.
    #[test]
    fn english_comes_after_any_other_language() {
        let english = in_one(ENGLISH);
        let is_short = |line: &str| line.chars().count() <= WIDTH;
        assert!(english.lines().all(is_short), "{english}");
        assert_eq!(in_both(&english, &english), english);
        let text = in_both("dieser Ordner", &english);
        let starts = say(ENGLISH, "english.below") + "\n\ndieser Ordner\n";
        assert!(text.starts_with(&starts) && text.ends_with(&english));
    }

    #[test]
    fn it_is_in_the_journals_language() {
        let journal = tempfile::tempdir().unwrap();
        let config = journal.path().join("config");
        std::fs::create_dir(&config).unwrap();
        for locale in packaged_locales() {
            let json = format!(r#"{{"identity": {{"language": "{locale}"}}}}"#);
            std::fs::write(config.join("journal.json"), json).unwrap();
            let text = in_both(&in_one(locale), &in_one(ENGLISH));
            assert_eq!(by_hand(journal.path()), text, "{locale}");
        }
    }
}
