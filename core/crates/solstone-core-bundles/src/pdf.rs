// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The text of a PDF. Its reader isn't built for Windows yet, where no bundle
//! can be saved to a drive either.

use std::sync::Arc;

use crate::insides::Why;
use crate::kind;
use crate::text::Text;

pub(crate) fn is_read(path: &str) -> bool {
    let name = kind::name(path);
    let is_pdf = kind::extension(name).as_deref() == Some("pdf");
    is_pdf && !name.starts_with("._") && cfg!(not(windows))
}

/// Its text, once there's room for as much as it can unpack to. The reader only
/// does so much for one file.
#[cfg(not(windows))]
pub(crate) fn read(
    file: Arc<Vec<u8>>,
    has_room: impl FnOnce(u64) -> Result<(), Why>,
) -> Result<Text, Why> {
    use solstone_core_pdf_text::PdfError;

    has_room(solstone_core_pdf_text::room_for(file.len()) as u64)?;
    match solstone_core_pdf_text::read(file, crate::text::LONGEST) {
        Ok(found) if found.is_cut && found.text.trim().is_empty() => Err(Why::TookTooLong),
        Ok(found) if found.has_gaps && found.text.trim().is_empty() => Err(Why::Damaged),
        Ok(found) => crate::text::kept(&found.text, found.is_cut || found.has_gaps),
        Err(PdfError::Locked) => Err(Why::Locked),
        Err(PdfError::Damaged) => Err(Why::Damaged),
    }
}

#[cfg(windows)]
pub(crate) fn read(_: Arc<Vec<u8>>, _: impl FnOnce(u64) -> Result<(), Why>) -> Result<Text, Why> {
    Err(Why::NoReader)
}

#[cfg(all(test, not(windows)))]
mod tests {
    use super::*;

    fn kids(next: usize) -> String {
        format!("[<</Type/Pages/Kids {next} 0 R>><</Type/Pages/Kids {next} 0 R>>]")
    }

    fn file(pages: &str, contents: &str, more: &str) -> Arc<Vec<u8>> {
        let font = "/Font<</F<</Subtype/Type1/BaseFont/Helvetica>>>>";
        let (mut file, mut at) = ("%PDF-1.4\n".to_owned(), String::new());
        for (number, object) in [
            "<</Type/Catalog/Pages 2 0 R>>",
            &format!("<</Type/Pages/Kids {pages}>>"),
            &format!("<</Type/Page/Contents 4 0 R/Resources<<{font}>>>>"),
            &format!("<<>>stream\nBT /F 9 Tf {contents} ET\nendstream"),
            // What's in here is in there twice, and so on.
            &kids(6),
        ]
        .into_iter()
        .map(str::to_owned)
        .chain((7..60).map(kids))
        .enumerate()
        {
            at += &format!("{:010} 00000 n \n", file.len());
            file += &format!("{} 0 obj{object}endobj\n", number + 1);
        }
        let start = file.len();
        file += &format!("xref\n0 59\n0000000000 65535 f \n{at}");
        file += &format!("trailer<</Size 59/Root 1 0 R{more}>>\nstartxref\n{start}\n%%EOF");
        Arc::new(file.into_bytes())
    }

    #[test]
    fn whats_found_and_why_not() {
        let has_room = |_| Ok(());
        let contents = |contents: &str| read(file("[3 0 R]", contents, ""), has_room);
        let is = contents("(The password is in the safe.) Tj").unwrap();
        assert_eq!(
            (is.text.trim_end(), is.cut),
            ("The password is in the safe.", false)
        );
        // A table of them, printed. Only the places say that it's a table.
        let table =
            "1 0 0 1 9 90 Tm (Site) Tj 1 0 0 1 99 90 Tm (User) Tj 1 0 0 1 199 90 Tm (Password) Tj";
        assert!(matches!(contents(table), Err(Why::HeldBack)));
        // Also further down, or on another page.
        let lines = "1 0 0 1 9 700 Tm 12 TL (one) Tj (two) ' (three) ' (four) ' (five) ' ";
        let below = format!("{lines}{table}");
        assert!(matches!(contents(&below), Err(Why::HeldBack)));
        // And on the very next line.
        let below = format!("{lines}{}", table.replace(" 90 Tm", " 640 Tm"));
        assert!(matches!(contents(&below), Err(Why::HeldBack)));
        // Some of it is drawn with a font that isn't there.
        let gaps = contents("(seen) Tj /G 9 Tf (unseen) Tj").unwrap();
        assert_eq!((gaps.text.trim_end(), gaps.cut), ("seen", true));
        let none = contents("/G 9 Tf (unseen) Tj");
        assert!(matches!(none, Err(Why::Damaged)));
        assert!(contents("").unwrap().text.is_empty());

        let locked = file("[3 0 R]", "(a) Tj", "/Encrypt<</Filter/Standard/V 99/R 9>>");
        assert!(matches!(read(locked, has_room), Err(Why::Locked)));
        let endless = file("5 0 R", "(a) Tj", "");
        assert!(matches!(read(endless, has_room), Err(Why::TookTooLong)));
        let whole = || file("[3 0 R]", "(a) Tj", "");
        assert!(matches!(
            read(whole(), |_| Err(Why::TooBig)),
            Err(Why::TooBig)
        ));
        assert!(
            read(whole(), |bytes| {
                assert!((32 << 20..64 << 20).contains(&bytes));
                Ok(())
            })
            .is_ok()
        );
    }
}
