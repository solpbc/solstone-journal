// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Files that look like stored secrets. They're listed like any other, and
//! their text isn't kept.

use unicode_normalization::UnicodeNormalization as _;

use crate::kind;

/// One word of a name that says it.
const WORDS: &[&str] = &[
    "password",
    "passwords",
    "passwd",
    "passcode",
    "passcodes",
    "passphrase",
    "passphrases",
    "passwort",
    "passwörter",
    "kennwort",
    "kennwörter",
    "contraseña",
    "contraseñas",
    "senha",
    "senhas",
    "пароль",
    "пароли",
];

/// These only say it of a file. A folder can have the best kept secrets of
/// Lisbon in it.
const ONLY_OF_FILES: &[&str] = &["credentials", "secrets"];

/// Several words, or a script that puts nothing between them.
const PHRASES: &[&str] = &[
    "recovery code",
    "recovery key",
    "recovery phrase",
    "backup code",
    "seed phrase",
    "private key",
    "client secret",
    "mot de passe",
    "mots de passe",
    "kata sandi",
    "mật khẩu",
    "รหัสผ่าน",
    "पासवर्ड",
    "密码",
    "密碼",
    "パスワード",
    "비밀번호",
];

/// Names that are always the same.
const NAMES: &[&str] = &[
    ".env",
    ".netrc",
    "_netrc",
    ".npmrc",
    ".pypirc",
    ".pgpass",
    ".my.cnf",
    ".htpasswd",
    ".git-credentials",
    "cookies",
    "cookies.txt",
    "cookies.json",
    "cookies.sqlite",
    "login data",
    "logins.json",
    ".dockercfg",
    "id_rsa",
    "id_dsa",
    "id_ecdsa",
    "id_ed25519",
    "wallet.dat",
    "shadow",
];

const EXTENSIONS: &[&str] = &[
    "env",
    "pem",
    "p8",
    "p12",
    "pfx",
    "ppk",
    "jks",
    "keystore",
    "kdb",
    "kdbx",
    "ovpn",
    "mobileconfig",
    "1pif",
    "1pux",
];

/// Columns and fields that passwords are exported under.
const FIELDS: &[&str] = &[
    "password",
    "passwd",
    "login_password",
    "passwort",
    "kennwort",
    "contraseña",
    "mot de passe",
    "senha",
    "пароль",
    "密码",
    "密碼",
    "パスワード",
    "비밀번호",
];

/// Only a column. In JSON it's mostly the folder that something ran in.
const COLUMN: &str = "pwd";

/// What KeePass and its relatives write into their XML, whatever the language.
const KEEPASS: &str = "<Key>Password</Key>";

/// How many lines a table's head is looked for in.
const HEAD: usize = 5;

/// Whether its name says so, or the name of a folder it's in.
pub(crate) fn by_name(path: &str) -> bool {
    let folders = path.rsplit_once('/').map_or("", |(folders, _)| folders);
    is_one(path) || is_full_of_them(folders)
}

/// Whether what's in a folder or a container with this path is secret.
pub(crate) fn is_full_of_them(path: &str) -> bool {
    path.split('/').any(|name| says_it(&plain(name), &[]))
}

/// In small letters, and with accents on them. Old Macs put them after.
fn plain(name: &str) -> String {
    name.nfc().collect::<String>().to_lowercase()
}

fn is_one(path: &str) -> bool {
    let name = plain(kind::name(path));
    let extension = kind::extension(&name).unwrap_or_default();
    if NAMES.contains(&name.as_str())
        || name.starts_with(".env.")
        || EXTENSIONS.contains(&extension.as_str())
    {
        return true;
    }
    if extension == "epub" {
        // Many a book has it in its title.
        return false;
    }
    says_it(&name, ONLY_OF_FILES)
}

fn says_it(name: &str, also: &[&str]) -> bool {
    let words: Vec<_> = name
        .split(|c: char| !c.is_alphanumeric() && !is_mark(c))
        .filter(|word| !word.is_empty())
        .collect();
    let text = words.join(" ");
    words
        .iter()
        .any(|word| WORDS.contains(word) || also.contains(word))
        || PHRASES.iter().any(|phrase| text.contains(phrase))
}

pub(crate) fn by_contents(text: &str) -> bool {
    text.lines().any(is_key) || text.contains(KEEPASS) || has_table_of_them(text) || has_field(text)
}

/// Looks at how each table begins, also one right below some text. One with
/// commas is only a table when it's all there is. Anywhere else, that's a
/// sentence.
fn has_table_of_them(text: &str) -> bool {
    let (mut all, mut here) = (0, 0);
    for line in text.lines() {
        if line.trim().is_empty() || line.starts_with('#') {
            // The next sheet comes after its name.
            here = 0;
            continue;
        }
        if all < HEAD && has_column(line, &[',', ';'])
            || here < HEAD && has_column(line, &['\t', '|'])
        {
            return true;
        }
        all += 1;
        here = if line.contains(['\t', '|']) {
            here + 1
        } else {
            0
        };
    }
    false
}

/// Accents that some scripts write after their letter.
fn is_mark(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' | '\u{900}'..='\u{97f}' | '\u{e00}'..='\u{e7f}')
}

fn is_key(line: &str) -> bool {
    line.contains("-----BEGIN ") && line.contains("PRIVATE KEY")
        || line.trim_start().starts_with("PuTTY-User-Key-File-")
}

/// The first line of a table with a column for them, or a row that has one.
fn has_column(line: &str, between: &[char]) -> bool {
    let is_one = |text: &str| is_field(text) || field(text) == COLUMN;
    line.contains(between) && line.split(between).any(is_one)
}

fn field(text: &str) -> String {
    plain(text.trim().trim_matches('"').trim())
}

fn is_field(text: &str) -> bool {
    FIELDS.contains(&field(text).as_str())
}

/// `"password": "something"`.
fn has_field(text: &str) -> bool {
    let mut parts = text.split('"').skip(1).peekable();
    while let Some(name) = parts.next() {
        if !is_field(name) {
            continue;
        }
        let is_value = parts.peek().is_some_and(|between| between.trim() == ":");
        if is_value && parts.nth(1).is_some_and(|value| !value.is_empty()) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_that_say_it() {
        for path in [
            "home/.env",
            "app/.env.production",
            "prod.env",
            ".ssh/id_ed25519",
            "certs/server.PEM",
            "vault.kdbx",
            "My Passwords.docx",
            "wifi-password.txt",
            "chrome_passwords.csv",
            "aws/credentials",
            "app/secrets.yaml",
            "github recovery codes.txt",
            "GitHub-Recovery-Codes.txt",
            "Passwörter 2019.xlsx",
            "mots_de_passe.txt",
            "我的密码.txt",
            "パスワード一覧.xlsx",
            "รหัสผ่าน.txt",
            "Mật khẩu.docx",
            "Passwords/gmail.txt",
            "Passwo\u{308}rter/bank.txt",
            "Contrasen\u{303}as/bank.txt",
            "\u{1107}\u{1175}\u{1106}\u{1175}\u{11af}\u{1107}\u{1165}\u{11ab}\u{1112}\u{1169}.txt",
            "old/recovery codes/a/1.png",
            "client_secret_12.json",
            "firefox/cookies.sqlite",
        ] {
            assert!(by_name(path), "{path}");
        }
        for path in [
            "The Secret Garden.txt",
            "Password Protected.epub",
            "secretary notes.txt",
            "id_ed25519.pub",
            "environment.txt",
            "monkey.txt",
            "keyboard.md",
            "cookies/oat and raisin.txt",
            ".ssh/config",
            "secrets/readme.md",
            "Budget 2019.key",
        ] {
            assert!(!by_name(path), "{path}");
        }
    }

    /// Names are looked up in this form.
    #[test]
    fn the_words_are_plain() {
        let all = [WORDS, ONLY_OF_FILES, PHRASES, NAMES, EXTENSIONS, FIELDS];
        assert!(all.concat().iter().all(|word| plain(word) == *word));
    }

    #[test]
    fn a_zip_full_of_them() {
        assert!(is_full_of_them("backup/passwords.zip"));
        assert!(is_full_of_them("Passwords.zip"));
        assert!(!is_full_of_them("backup/photos.zip"));
        assert!(!is_full_of_them("Best kept secrets of Lisbon"));
    }

    #[test]
    fn contents_that_say_it() {
        for text in [
            "notes\n-----BEGIN OPENSSH PRIVATE KEY-----\nb3Bl",
            "-----BEGIN PGP PRIVATE KEY BLOCK-----",
            "PuTTY-User-Key-File-3: ssh-ed25519",
            "name,url,username,password\nbank,https://a.example,me,x",
            "\"Title\";\"Login\";\"Password\"\na;b;c",
            "Sheet1\nSite\tUser\tPassword\na\tb\tc",
            "| site | password |",
            "# Trips\n\n| to | by |\n\n# Logins\n\n| site | password |",
            "One\nTwo\nThree\nFour\nFive\nSite\tUser\tPassword\na\tb\tc",
            "bank\nuser;me\npassword;x",
            "Name,Url,Login,Pwd\nbank,https://a.example,me,x",
            r#"{"type":"service_account","private_key":"-----BEGIN PRIVATE KEY-----\nMIIE"}"#,
            r#"{"items":[{"login":{"username":"me","password":"x"}}]}"#,
            r#"{"password" : "x"}"#,
            "<String><Key>Password</Key><Value ProtectInMemory=\"True\">x</Value></String>",
        ] {
            assert!(by_contents(text), "{text}");
        }
        for text in [
            "I forgot my password, and the bank sent a new one.",
            "One\nTwo\nThree\nFour\nFive\nIt asks for a name, password, and a date.",
            "-----BEGIN CERTIFICATE-----",
            "password",
            r#"{"password": null, "name": "x"}"#,
            r#"{"password": "", "name": "x"}"#,
            r#"{"help": "password", "name": "x"}"#,
            r#"{"pwd": "/home/me/trip", "cmd": "ls"}"#,
            "",
        ] {
            assert!(!by_contents(text), "{text}");
        }
    }
}
