// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The text of PDFs that other programs made, and of ones made here, a line of
//! PDF at a time. The ones in `fixtures/` are from Chrome 159, cairo by way of
//! librsvg 2.58, and qpdf 11.9.

use std::fmt::Write;
use std::sync::Arc;
use std::time::{Duration, Instant};

use solstone_core_pdf_text::{PdfError, Text, read};

const LONGEST: usize = 512_000;

fn fixture(name: &str) -> Vec<u8> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");
    std::fs::read(format!("{folder}/{name}")).unwrap()
}

fn text(file: Vec<u8>) -> String {
    let found = read(Arc::new(file), LONGEST).unwrap();
    assert!(!found.is_cut);
    found.text
}

#[test]
fn what_other_programs_made() {
    let chrome = text(fixture("chrome.pdf"));
    for line in [
        "The harbour",
        "We took the chrome ferry. The first officer waved an old flag at every ship",
        "Мы поехали на пароме.",
        "我们坐渡轮去了岛上。",
        "Left column begins here and says what the crew",
        "The second page has the way back.",
    ] {
        assert!(chrome.contains(line), "{line}: {chrome}");
    }
    let at = |words: &str| chrome.find(words).unwrap();
    assert!(at("anybody else was up") < at("Right column"), "{chrome}");
    assert!(at("coffee") < at("3.20") && at("3.20") < at("tickets"));
    let cairo = text(fixture("cairo.pdf"));
    let lines: Vec<_> = cairo.lines().filter(|line| !line.is_empty()).collect();
    assert_eq!(
        lines,
        [
            "We took the cairo ferry to the harbour.",
            "Мы поехали на пароме.",
            "Price: €3.20 – café"
        ]
    );
}

#[test]
fn one_that_only_says_its_locked() {
    assert_eq!(text(fixture("opens.pdf")).trim_end(), "The way back.");
    assert_eq!(
        read(Arc::new(fixture("locked.pdf")), LONGEST),
        Err(PdfError::Locked)
    );
}

#[test]
fn what_isnt_one() {
    for file in [
        &b""[..],
        b"%PDF-1.7",
        b"Not at all.",
        b"%PDF-1.7\n1 0 obj<</Type/Catalog>>endobj trailer<</Root 1 0 R>>",
    ] {
        assert_eq!(
            read(Arc::new(file.to_vec()), LONGEST),
            Err(PdfError::Damaged)
        );
    }
    // Without its end, the parser finds the parts by themselves.
    let mut file = made("BT /F 9 Tf (Cut short.) Tj ET", HELVETICA, &[]);
    file.truncate(file.len() - 60);
    assert_eq!(text(file).trim_end(), "Cut short.");
}

const HELVETICA: &str = "/Font<</F<</Subtype/Type1/BaseFont/Helvetica/Encoding/WinAnsiEncoding>>>>";

/// A file with one page, what it needs, and the objects from 5 on.
fn made(contents: &str, resources: &str, others: &[&[u8]]) -> Vec<u8> {
    let page = format!("<</Type/Page/Parent 2 0 R/Contents 4 0 R/Resources<<{resources}>>>>");
    let first = [
        b"<</Type/Catalog/Pages 2 0 R>>".to_vec(),
        b"<</Type/Pages/Kids[3 0 R]/Count 1>>".to_vec(),
        page.into_bytes(),
        stream("", contents.as_bytes()),
    ];
    let others = others.iter().map(|object| object.to_vec());
    file_of(first.into_iter().chain(others))
}

fn file_of(objects: impl IntoIterator<Item = Vec<u8>>) -> Vec<u8> {
    let (mut file, mut at) = (b"%PDF-1.7\n".to_vec(), String::new());
    let mut count = 1;
    for object in objects {
        writeln!(at, "{:010} 00000 n ", file.len()).unwrap();
        file.extend(format!("{count} 0 obj\n").as_bytes());
        file.extend(object);
        file.extend(b"\nendobj\n");
        count += 1;
    }
    let start = file.len();
    let end = format!(
        "xref\n0 {count}\n0000000000 65535 f \n{at}trailer\n<</Size {count}/Root 1 0 R>>\nstartxref\n{start}\n%%EOF\n"
    );
    file.extend(end.as_bytes());
    file
}

fn stream(dict: &str, contents: &[u8]) -> Vec<u8> {
    let start = format!("<<{dict}/Length {}>>stream\n", contents.len());
    [start.as_bytes(), contents, b"\nendstream"].concat()
}

/// The text of one page that's drawn like this.
fn drawn(contents: &str, resources: &str, others: &[&[u8]]) -> String {
    let text = text(made(contents, resources, others));
    text.trim_end().to_owned()
}

#[test]
fn letters_find_their_place() {
    for (contents, text) in [
        ("BT /F 10 Tf 9 90 Td (one) Tj ( two) Tj ET", "one two"),
        ("BT /F 10 Tf [(o)20(n)-10(e)-300(two)] TJ ET", "one two"),
        (
            "BT /F 10 Tf 12 TL (one) Tj T* (two) Tj (three) ' ET",
            "one\ntwo\nthree",
        ),
        ("BT /F 10 Tf 0 -12 TD (one) Tj T* (two) Tj ET", "one\ntwo"),
        (
            "BT /F 10 Tf (one) Tj 1 0 0 1 40 0 Tm (two) Tj ET",
            "one\ttwo",
        ),
        // Set wide, and still one word. Then a letter that's raised.
        ("BT /F 10 Tf 5 Tc (wide) Tj 0 Tc 4 Ts (2) Tj ET", "wide2"),
        ("BT /F 10 Tf 20 Tw (one two) Tj ET", "one\ttwo"),
        // Turned, twice as big, and back.
        (
            "q 0 2 -2 0 0 0 cm BT /F 10 Tf (up) Tj 11 0 Td ( on) Tj ET Q BT /F 10 Tf (flat) Tj ET",
            "up on\nflat",
        ),
        (
            "BT /F 10 Tf (caf\\351 \\200 \\223x\\224) Tj ET",
            "café € “x”",
        ),
        ("BT /F 10 Tf (seen) Tj 3 Tr ( unseen) Tj ET", "seen unseen"),
        ("BT /None 10 Tf (no font) Tj ET", ""),
        ("Q Q EMC ET Tj BT /F 10 Tf ) (a) Tj", "a"),
        (
            "/Span<</ActualText(both)>>BDC BT /F 9 Tf (b) Tj (o) Tj ET EMC BT /F 9 Tf 40 0 Td (x) Tj ET",
            "both\tx",
        ),
        (
            "/Span/M BDC /P BMC BT /F 9 Tf (abc) Tj ET EMC EMC BT /F 9 Tf 90 0 Td (x) Tj ET",
            "ж\tx",
        ),
        // The letters say how much room it takes, and where.
        (
            "/Span<</ActualText(fi)>>BDC BT /F 10 Tf 50 0 Td (mm) Tj EMC (rst) Tj ET",
            "first",
        ),
        (
            "BT /F 10 Tf (of) Tj /Span<</ActualText()>>BDC (-) Tj EMC (fer) Tj ET",
            "offer",
        ),
        // A picture that says something, with no end to it.
        (
            "BT /F 9 Tf (a) Tj ET /Span<</ActualText(map)>>BDC /P Do",
            "amap",
        ),
    ] {
        let resources = format!(r"{HELVETICA}/Properties<</M<</ActualText<FEFF0436>>>>>");
        assert_eq!(drawn(contents, &resources, &[]), text, "{contents}");
    }
}

#[test]
fn forms_and_notes() {
    let resources = format!("{HELVETICA}/XObject<</A 5 0 R/B 6 0 R>>");
    let inner = stream(
        "/Subtype/Form/Matrix[1 0 0 1 50 0]",
        b"BT /F 9 Tf (inner) Tj ET",
    );
    let own = stream(
        "/Subtype/Form/Resources<</Font<</F<</Subtype/Type1/BaseFont/Symbol>>>>/XObject<</A 5 0 R/B 6 0 R>>>>",
        b"BT /F 9 Tf (abg) Tj ET /A Do /B Do",
    );
    let contents = "BT /F 9 Tf (outer) Tj ET /A Do q 1 0 0 1 0 -20 cm /B Do Q";
    let file = made(contents, &resources, &[&inner, &own]);
    // That the second draws itself leads nowhere.
    assert_eq!(text(file).trim_end(), "outer\tinner\n\nαβγ\tιννερ");

    // Each of these draws the next one, up to a point.
    let forms: Vec<_> = (6..26)
        .map(|next| {
            let next = format!("/Subtype/Form/Resources<</XObject<</A {next} 0 R>>>>");
            stream(&next, b"BT /F 9 Tf (a) Tj ET /A Do")
        })
        .collect();
    let forms: Vec<_> = forms.iter().map(|form| &form[..]).collect();
    let found = quick(made("/A Do", &resources, &forms), LONGEST);
    assert_eq!(
        (found.text.trim_end(), found.is_cut),
        (&*"a".repeat(12), true)
    );
}

/// A form without fonts of its own uses the page's, and the first page here has
/// none. That it had no text there says nothing about the next one.
#[test]
fn a_form_that_uses_the_pages_fonts() {
    let page = |fonts: &str| {
        let page = format!(
            "<</Type/Page/Contents 5 0 R/Resources<<{fonts}/XObject<</A 6 0 R/B 7 0 R>>>>>>"
        );
        page.into_bytes()
    };
    let found = read(
        Arc::new(file_of([
            b"<</Type/Catalog/Pages 2 0 R>>".to_vec(),
            b"<</Type/Pages/Kids[3 0 R 4 0 R]/Count 2>>".to_vec(),
            page(""),
            page(HELVETICA),
            stream("", b"/B Do"),
            stream(
                "/Subtype/Form/Resources<</ProcSet[/PDF]>>",
                b"BT /F 9 Tf (a letterhead) Tj ET",
            ),
            // The one around it only passes them on.
            stream("/Subtype/Form/Resources<</XObject<</A 6 0 R>>>>", b"/A Do"),
        ])),
        LONGEST,
    );
    let found = found.unwrap();
    assert_eq!(
        (found.text.trim(), found.is_cut, found.has_gaps),
        ("a letterhead", false, true)
    );
}

/// Fields can use the fonts of the whole form, and some that are empty name one
/// that's nowhere. Only text that's missing is a gap.
#[test]
fn fields_without_a_font() {
    let found = |fonts: &str, field: &str, look: &str| {
        let catalog = format!("<</Type/Catalog/Pages 2 0 R/AcroForm<</DR<<{fonts}>>>>>>");
        let page = b"<</Type/Page/Annots[4 0 R]>>".to_vec();
        let field = format!("<</Subtype/Widget/AP<</N 5 0 R>>{field}>>");
        let look = format!("BT /F 9 Tf ({look}) Tj ET");
        let file = file_of([
            catalog.into_bytes(),
            b"<</Type/Pages/Kids[3 0 R]>>".to_vec(),
            page,
            field.into_bytes(),
            stream("/Subtype/Form", look.as_bytes()),
        ]);
        let found = read(Arc::new(file), LONGEST).unwrap();
        (found.text.trim_end().to_owned(), found.has_gaps)
    };
    assert_eq!(found(HELVETICA, "", "drawn"), ("drawn".to_owned(), false));
    assert_eq!(found("", "", ""), (String::new(), false));
    assert_eq!(found("", "", "drawn"), (String::new(), true));
    let value = found("", "/V(filled in)", "drawn");
    assert_eq!(value, ("filled in".to_owned(), false));
}

/// Each is looked at, and the long list they're all in isn't.
#[test]
fn a_form_with_thousands_of_fields() {
    const FIELDS: usize = 4_900;
    let numbers = |from: usize| (from..from + FIELDS).map(|n| format!("{n} 0 R "));
    let fields = numbers(5).collect::<String>();
    let first = [
        b"<</Type/Catalog/Pages 2 0 R>>".to_vec(),
        b"<</Type/Pages/Kids[3 0 R]>>".to_vec(),
        format!("<</Type/Page/Annots[{fields}]>>").into_bytes(),
        format!("<</T(all)/Kids[{}]>>", fields.repeat(20)).into_bytes(),
    ];
    let field = |n: usize| match n {
        4_000 => b"<</Subtype/Widget/T(a)/Ff 0/V(the only one)/Parent 4 0 R>>".to_vec(),
        _ => b"<</Subtype/Widget/T(a)/Parent 4 0 R>>".to_vec(),
    };
    let found = quick(
        file_of(first.into_iter().chain((0..FIELDS).map(field))),
        LONGEST,
    );
    assert_eq!(
        (found.text.trim_end(), found.is_cut, found.has_gaps),
        ("the only one", false, false)
    );
}

/// What can't be read is said, and the rest is there.
#[test]
fn what_couldnt_be_read() {
    let objects = |kids: &str, contents: Vec<u8>| {
        let page = |contents: u8| {
            let page = format!("<</Type/Page/Contents {contents} 0 R/Resources<<{HELVETICA}>>>>");
            page.into_bytes()
        };
        file_of([
            b"<</Type/Catalog/Pages 2 0 R>>".to_vec(),
            format!("<</Type/Pages/Kids[{kids}]>>").into_bytes(),
            page(5),
            page(6),
            contents,
            stream("", b"BT /F 9 Tf (still there) Tj ET"),
        ])
    };
    let fine = || stream("", b"0 0 9 9 re f");
    let broken = stream("/Filter/FlateDecode", b"not at all");
    let picture = stream("/Filter/DCTDecode", b"");
    // One block of four letters that isn't the last, and nothing after it.
    let ends_early = stream("/Filter/FlateDecode", b"\x78\x01\x00\x04\x00\xfb\xff    ");
    let nothing = stream("/Filter/FlateDecode", b"");
    for (name, file, has_gaps) in [
        ("whole", objects("3 0 R 4 0 R", fine()), false),
        ("contents", objects("3 0 R 4 0 R", broken), true),
        ("no contents", objects("3 0 R 4 0 R", picture), true),
        ("ends early", objects("3 0 R 4 0 R", ends_early), true),
        ("empty", objects("3 0 R 4 0 R", nothing), false),
        ("null", objects("3 0 R 4 0 R", b"null".to_vec()), true),
        (
            "one of several",
            objects("3 0 R 4 0 R", b"[6 0 R 99 0 R]".to_vec()),
            true,
        ),
        (
            "a branch of pages",
            objects("5 0 R 4 0 R", b"<</Type/Pages/Kids 99 0 R>>".to_vec()),
            true,
        ),
        (
            "a page that isn't there",
            objects("99 0 R 4 0 R", fine()),
            true,
        ),
    ] {
        let found = read(Arc::new(file), LONGEST).unwrap();
        assert_eq!(
            (
                found.text.trim_end().ends_with("still there"),
                found.is_cut,
                found.has_gaps
            ),
            (true, false, has_gaps),
            "{name}"
        );
    }
    // A form that's in the list, and one that isn't.
    let resources = format!("{HELVETICA}/XObject<</A 99 0 R>>");
    for (name, has_gaps) in [("A", true), ("B", false)] {
        let contents = format!("BT /F 9 Tf (still there) Tj ET /{name} Do");
        let found = read(Arc::new(made(&contents, &resources, &[])), LONGEST).unwrap();
        assert_eq!(found.text.trim_end(), "still there");
        assert_eq!((found.is_cut, found.has_gaps), (false, has_gaps), "{name}");
    }
}

#[test]
fn whats_on_a_page_besides_its_contents() {
    let looks = |text: &str| {
        let dict = format!("/Subtype/Form/Resources<<{HELVETICA}>>");
        stream(&dict, format!("BT /F 9 Tf ({text}) Tj ET").as_bytes())
    };
    let mark = stream("/Subtype/Form", b"0 0 9 9 re f");
    // The first one isn't there. The numbers of the others start at 6.
    let notes = [
        "<</Subtype/FreeText/AP<</N 4 0 R>>>>",
        "<</Subtype/FreeText/F 2/AP<</N 4 0 R>>>>",
        "<</Subtype/Popup/AP<</N 4 0 R>>>>",
        "<</Subtype/Widget/AS/On/AP<</N<</On 5 0 R/Off 4 0 R>>>>>>",
        "<</Subtype/Highlight/AP<</N 17 0 R>>/Contents(so it says)>>",
        "<</Subtype/Widget/Ff 1/V<FEFF0436>>>",
        "<</Subtype/Widget/Parent<</V(in two places)>>>>",
        "<</Subtype/Widget/Ff 8192/V(a secret)>>",
        // Its picture has a letter in it. That's not what it says.
        "<</Subtype/Text/AP<</N 4 0 R>>/Contents(don\\220t)>>",
        "<</Subtype/Widget/Parent<</V(a secret)/Parent<</Ff 8192>>>>>>",
        "<</Subtype/Widget/Parent<</Parent<</V(further up)>>>>>>",
    ];
    let page = "<</Type/Page/Parent 2 0 R/Annots[99 0 R 6 0 R 7 0 R 8 0 R 9 0 R 10 0 R 11 0 R 12 0 R 13 0 R 14 0 R 15 0 R 16 0 R]>>";
    let first = [
        "<</Type/Catalog/Pages 2 0 R>>",
        "<</Type/Pages/Kids[3 0 R]/Count 1>>",
        page,
    ];
    let first = first.into_iter().map(|object| object.as_bytes().to_vec());
    let notes = notes.into_iter().map(|note| note.as_bytes().to_vec());
    let objects = first.chain([looks("a note"), looks("ticked")]).chain(notes);
    assert_eq!(
        text(file_of(objects.chain([mark]))).trim_end(),
        "a note\nticked\nso it says\nж\nin two places\ndon’t\nfurther up"
    );
}

/// A head on every page, drawn by one form, and one list for all of them.
#[test]
fn what_pages_share() {
    const PAGES: usize = 2_000;
    let numbers = |from: usize| (from..from + PAGES).map(|n| format!("{n} 0 R "));
    let kids = numbers(6).collect::<String>();
    let logo = "0 0 9 9 re f ".repeat(8_000);
    let list = (0..PAGES)
        .map(|n| format!("/I{n} 5 0 R"))
        .collect::<String>();
    let first = [
        b"<</Type/Catalog/Pages 2 0 R>>".to_vec(),
        format!("<</Type/Pages/Kids[{kids}]/Count {PAGES}>>").into_bytes(),
        format!("<<{HELVETICA}/XObject<</L 5 0 R{list}>>>>").into_bytes(),
        stream("", b"/L Do BT /F 9 Tf (one of them) Tj ET"),
        stream("/Subtype/Form/Resources<<>>", logo.as_bytes()),
    ];
    let page = "<</Type/Page/Parent 2 0 R/Resources 3 0 R/Contents 4 0 R>>";
    let pages = std::iter::repeat_n(page.as_bytes().to_vec(), PAGES);
    let text = text(file_of(first.into_iter().chain(pages)));
    assert_eq!(
        text.lines().filter(|line| *line == "one of them").count(),
        PAGES
    );
}

/// A picture isn't read to step over it, however often it's drawn.
#[test]
fn a_big_picture_behind_every_page() {
    const PAGES: usize = 300;
    let kids: String = (6..6 + PAGES).map(|n| format!("{n} 0 R ")).collect();
    let first = [
        b"<</Type/Catalog/Pages 2 0 R>>".to_vec(),
        format!("<</Type/Pages/Kids[{kids}]/Count {PAGES}>>").into_bytes(),
        format!("<<{HELVETICA}/XObject<</P 5 0 R>>>>").into_bytes(),
        stream("", b"/P Do BT /F 9 Tf (one of them) Tj ET"),
        stream("/Subtype/Image/Filter/DCTDecode", &vec![7; 4 << 20]),
    ];
    let page = "<</Type/Page/Parent 2 0 R/Resources 3 0 R/Contents 4 0 R>>";
    let pages = std::iter::repeat_n(page.as_bytes().to_vec(), PAGES);
    let found = quick(file_of(first.into_iter().chain(pages)), LONGEST);
    assert_eq!((found.is_cut, found.has_gaps), (false, false));
    let lines = found.text.lines().filter(|line| *line == "one of them");
    assert_eq!(lines.count(), PAGES);
}

/// How a file says which letter a code is.
#[test]
fn fonts_of_every_kind() {
    let to_unicode = b"/CIDInit /ProcSet findresource begin 12 dict begin begincmap
1 begincodespacerange <0000> <FFFF> endcodespacerange
2 beginbfchar <0003> <0041> <0004> <00660069> endbfchar
1 beginbfrange <0010> <0012> <0430> endbfrange endcmap end end";
    let wide = |encoding: &str, more: &str, ordering: &str| {
        format!(
            "<</Subtype/Type0/Encoding{encoding}/DescendantFonts[<</Subtype/CIDFontType2/CIDSystemInfo<</Registry(Adobe)/Ordering({ordering})>>{more}>>]>>"
        )
    };
    let says = "<</Subtype/Type0/Encoding/Identity-H/ToUnicode 6 0 R/DescendantFonts[<</W[3[500 600]16 18 2000]>>]>>".to_owned();
    let type_1 = b"%!PS\n/Encoding 256 array\ndup 1 /T put\ndup 2 /h put\ndup 3/e put\ndup 3 /eacute put\nreadonly def currentfile eexec junk dup 4 /x put";
    let cases: Vec<(&str, String, Vec<u8>, &str)> = vec![
        ("<000300040010 0012>", says, stream("", to_unicode), "Afiав"),
        (
            "<82A082A24142>",
            wide("/90ms-RKSJ-H", "", "Japan1"),
            Vec::new(),
            "あいAB",
        ),
        ("<004100E9>", wide("/UniGB-UCS2-H", "", "GB1"), Vec::new(), "Aé"),
        (
            "<00010002>",
            wide("/Identity-H", "/FontDescriptor<</FontFile2 6 0 R>>", "Identity"),
            stream("", &truetype(&[('ж', 1), ('q', 2)])),
            "жq",
        ),
        (
            "<00050006>",
            wide(
                "/Identity-H",
                "/CIDToGIDMap 7 0 R/FontDescriptor<</FontFile2 6 0 R>>",
                "Identity",
            ),
            stream("", &truetype(&[('ж', 1), ('q', 2)])),
            "qж",
        ),
        (
            "<010203>",
            "<</Subtype/Type1/BaseFont/X/FontDescriptor<</FontFile 6 0 R>>>>".to_owned(),
            stream("", type_1),
            "Thé",
        ),
        (
            "<4101>",
            "<</Subtype/Type1/BaseFont/X/FontDescriptor<</FontFile3 6 0 R>>>>".to_owned(),
            stream("/Subtype/Type1C", &compact()),
            "Aß",
        ),
        (
            "<0102 03 04>",
            "<</Subtype/Type1/Encoding<</Differences[1/a/afii10066/f_i 4/nothing]>>>>".to_owned(),
            Vec::new(),
            "aбfi",
        ),
        (
            "<4142>",
            "<</Subtype/Type3/FontMatrix[.01 0 0 .01 0 0]/FontBBox[0 0 60 90]/FirstChar 65/Widths[60 60]/Encoding<</Differences[65/a65/G42]>>>>".to_owned(),
            Vec::new(),
            "AB",
        ),
        ("(lm)", "<</Subtype/Type1/BaseFont/ZapfDingbats>>".to_owned(), Vec::new(), ""),
    ];
    for (shown, font, other, text) in cases {
        let contents = format!("BT /F 10 Tf {shown} Tj ET");
        let map = stream("", &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 1]);
        let others = [font.as_bytes(), &other, &map];
        let drawn = drawn(&contents, "/Font<</F 5 0 R>>", &others);
        assert_eq!(drawn.replace([' ', '\n'], ""), text, "{font}");
    }
}

/// Only the table that says which glyph a letter has.
fn truetype(letters: &[(char, u8)]) -> Vec<u8> {
    let mut groups = Vec::new();
    for (letter, glyph) in letters {
        let letter = u32::from(*letter);
        let group = [letter, letter, u32::from(*glyph)];
        groups.push(group.map(u32::to_be_bytes).concat());
    }
    groups.sort();
    let long = |number: usize| u32::try_from(number).unwrap().to_be_bytes();
    let head = [
        &[0, 12, 0, 0][..],
        &long(16 + 12 * groups.len()),
        &[0; 4],
        &long(groups.len()),
    ];
    let index = [0, 0, 0, 1, 0, 3, 0, 10, 0, 0, 0, 12];
    let table = [&index[..], &head.concat(), &groups.concat()].concat();
    let font = [0, 1, 0, 0, 0, 1, 0, 16, 0, 0, 0, 0];
    [
        &font[..],
        b"cmap",
        &[0; 4],
        &long(28),
        &long(table.len()),
        &table,
    ]
    .concat()
}

/// A font in the compact format with two glyphs: `A`, at 65 as usual, and
/// `germandbls`, at 1.
fn compact() -> Vec<u8> {
    let index = |items: &[&[u8]]| {
        let mut index = vec![0, u8::try_from(items.len()).unwrap(), 1, 1];
        let mut end = 1;
        for item in items {
            end += u8::try_from(item.len()).unwrap();
            index.push(end);
        }
        [index, items.concat()].concat()
    };
    // Every offset takes three bytes, so that it doesn't matter what it is.
    let top = |charset: usize, encoding: usize, glyphs: usize| {
        let mut top = Vec::new();
        for (offset, operator) in [(charset, 15), (encoding, 16), (glyphs, 17)] {
            let [high, low] = u16::try_from(offset).unwrap().to_be_bytes();
            top.extend([28, high, low, operator]);
        }
        top
    };
    let start = |top: &[u8]| {
        let names = [index(&[b"X"]), index(&[top]), vec![0, 0], vec![0, 0]];
        [vec![1, 0, 4, 1], names.concat()].concat()
    };
    let at = start(&top(0, 0, 0)).len();
    let charset = [0, 0, 34, 0, 149];
    let encoding = [0, 2, 65, 1];
    let glyphs = index(&[&[14], &[14], &[14]]);
    let top = top(at, at + charset.len(), at + charset.len() + encoding.len());
    [&start(&top)[..], &charset, &encoding, &glyphs].concat()
}

/// Reads it as the journal does, and not for long.
fn quick(file: Vec<u8>, longest: usize) -> Text {
    let since = Instant::now();
    let reads = std::thread::Builder::new().stack_size(16 << 20);
    let reads = reads.spawn(move || read(Arc::new(file), longest)).unwrap();
    let found = reads.join().unwrap().unwrap();
    let took = since.elapsed();
    assert!(took < Duration::from_secs(30), "{took:?}");
    found
}

/// None of these is big, and each asks for more than it gets.
#[test]
fn more_work_than_a_file_gets() {
    // Each form draws the next one twenty times.
    let forms = |draws: &str, font: &str| {
        let form = |next| {
            let dict = format!("/Subtype/Form/Resources<<{font}/XObject<</N {next} 0 R>>>>");
            stream(&dict, format!("{draws} /N Do ").repeat(20).as_bytes())
        };
        let forms: Vec<_> = (6..17).map(form).collect();
        let forms: Vec<_> = forms.iter().map(Vec::as_slice).collect();
        made("/N Do", "/XObject<</N 5 0 R>>", &forms)
    };
    // The text fits, and drawing it doesn't end.
    let letters = "BT /F 9 Tf (\\001) Tj ET";
    assert!(quick(forms(letters, HELVETICA), LONGEST).is_cut);
    // Shapes are only drawn once, to see that there's no text in them.
    let found = quick(forms("0 0 9 9 re f", ""), LONGEST);
    assert_eq!((found.text.trim(), found.is_cut), ("", false));

    let letters = format!("BT /F 9 Tf ({}) Tj ET", "so on ".repeat(1_000));
    let found = quick(made(&letters, HELVETICA, &[]), 100);
    assert!(found.is_cut);
    assert_eq!(found.text.chars().count(), 100);

    // What came before the end of its share stays.
    let contents = format!("BT /F 9 Tf (first) Tj ET{}", " q".repeat(3_000_000));
    let found = quick(made(&contents, HELVETICA, &[]), LONGEST);
    assert_eq!((found.text.trim_end(), found.is_cut), ("first", false));
    let contents = format!("BT /F 9 Tf {} Tj ET", "(a)".repeat(200_000));
    let found = quick(made(&contents, HELVETICA, &[]), LONGEST);
    assert_eq!((found.text.trim_end().len(), found.is_cut), (100_000, true));
}

/// The parser counts what it does. Each of these is a few megabytes at most,
/// and would take minutes, gigabytes or all of the stack.
#[test]
fn more_than_the_parser_gives() {
    let first = b"BT /F 9 Tf (first) Tj ET ";
    let catalog = || b"<</Type/Catalog/Pages 2 0 R>>".to_vec();
    let one_page = || b"<</Type/Pages/Kids[3 0 R]/Count 1>>".to_vec();
    let page = |contents: &str| {
        let page = format!("<</Type/Page/Contents[{contents}]/Resources<<{HELVETICA}>>>>");
        page.into_bytes()
    };
    let cut = |name: &str, file: Vec<u8>, text: &str| {
        let found = quick(file, LONGEST);
        assert_eq!(
            (found.text.trim_end(), found.is_cut),
            (text, true),
            "{name}"
        );
    };

    // 64 times as much, three times over. Each has its own end.
    let end = |rest: &[u8]| [&[rest.len() as u8 - 1][..], rest, &[128]].concat();
    let bomb = [&[129; 8_000][..], &end(&end(&end(b" ")))].concat();
    let bomb = stream("/Filter[/RL/RL/RL]", &bomb);
    let objects = [
        catalog(),
        one_page(),
        page("4 0 R 5 0 R"),
        stream("", first),
        bomb,
    ];
    cut("unpacks to a lot", file_of(objects), "");

    let again = "5 0 R ".repeat(20_000);
    let objects = [
        catalog(),
        one_page(),
        page(&again),
        stream("", first),
        stream("", &[b' '; 150_000]),
    ];
    cut("copied again and again", file_of(objects), "");

    // Kids that are right there, two for each. Ones that lead back end at once.
    let tree = |leads_back: bool| {
        let pages = b"<</Type/Pages/Kids 3 0 R>>".to_vec();
        let kids = (4..60).map(|next| {
            let next = if leads_back { 3 } else { next };
            let kid = format!("<</Type/Pages/Kids {next} 0 R>>");
            format!("[{kid}{kid}]").into_bytes()
        });
        file_of([catalog(), pages].into_iter().chain(kids))
    };
    cut("a tree of pages", tree(false), "");
    let back = read(Arc::new(tree(true)), LONGEST);
    assert_eq!(back, Err(PdfError::Damaged));

    // Something with a long list of its own, drawn again and again. It names a
    // font of the page, so it has to be looked at each time.
    let contents = format!("BT /F 9 Tf (first) Tj ET {}", "/N Do ".repeat(300_000));
    let resources = format!("{HELVETICA}/XObject<</N 5 0 R>>");
    let list = format!("/X[{}]", "0 ".repeat(50_000));
    let form = stream(&format!("/Subtype/Form{list}"), b"BT /F 9 Tf ET");
    let file = made(&contents, &resources, &[&form]);
    cut("one object read again and again", file, "first");
    // A picture is only looked at once.
    let picture = stream(&format!("/Subtype/Image{list}"), b"");
    let found = quick(made(&contents, &resources, &[&picture]), LONGEST);
    assert_eq!((found.text.trim_end(), found.is_cut), ("first", false));

    // Spaces to go over, to see that it doesn't end after them. It ended before.
    let start = b"<</Subtype/Form/Length 31>>stream\nBT /F 9 Tf ET\nendstream endobj\n";
    let form = [&start[..], &[b' '; 1 << 20]].concat();
    let file = made(&contents, &resources, &[&form]);
    cut("spaces after the end", file, "first");

    // A comment that goes on to the end of the file, begun again and again.
    let file = [&b"%PDF-1.7\n"[..], &b"<<%x ".repeat(200_000)].concat();
    cut("comments in comments", file, "");

    // Blocks of ten bits with nothing in them. Each has tables to set up.
    let blocks = [&b"\x78\x01"[..], &[2, 8, 0x20, 0x80, 0].repeat(200_000)].concat();
    let objects = [
        catalog(),
        one_page(),
        page(&format!("4 0 R {}", "5 0 R ".repeat(30))),
        stream("", first),
        stream("/Filter/FlateDecode", &blocks),
    ];
    cut("empty blocks", file_of(objects), "");

    // What marked contents say, and then letters that mean nothing.
    let said = "a".repeat(400_000);
    let contents = format!(
        "BT /F 9 Tf /Span<</ActualText({said})>>BDC (x) Tj EMC ({}) Tj ET",
        "\u{1}".repeat(200_000)
    );
    let found = quick(made(&contents, HELVETICA, &[]), LONGEST);
    assert_eq!(
        (found.text.trim_end().len(), found.is_cut),
        (400_000, false)
    );

    // Long texts for one letter, that end in one that means nothing.
    let long = "0041".repeat(100_000);
    let map = format!("begincmap 1 beginbfchar <61> <{long}0000> endbfchar endcmap");
    let font = b"<</Subtype/Type1/BaseFont/Helvetica/ToUnicode 6 0 R>>";
    let contents = format!("BT /F 9 Tf (a{}) Tj ET", "a".repeat(400_000));
    let others = [&font[..], &stream("", map.as_bytes())];
    let found = quick(made(&contents, "/Font<</F 5 0 R>>", &others), LONGEST);
    assert!(found.is_cut && found.text.len() < 400_000);

    // Without an end, each of them is searched for through all the others.
    let mut file = made("BT /F 9 Tf (first) Tj ET", HELVETICA, &[]);
    file.truncate(file.windows(4).rposition(|at| at == b"xref").unwrap());
    for number in 5..60_000 {
        file.extend(format!("{number} 0 obj<</Type/ObjStm/N 1/Length 9>>stream\n").as_bytes());
    }
    file.extend(b"trailer<</Root 1 0 R>>");
    assert!(quick(file, LONGEST).is_cut);
}

/// How long the contents are is in a stream, and how long that one is in the
/// next, and so on.
#[test]
fn a_length_far_down() {
    let mut file = b"%PDF-1.7\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj
2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n"
        .to_vec();
    let page = format!("3 0 obj<</Type/Page/Contents 4 0 R/Resources<<{HELVETICA}>>>>endobj\n");
    file.extend(page.as_bytes());
    file.extend(
        b"4 0 obj<</Length 100000 0 R>>stream\nBT /F 9 Tf (still there) Tj ET\nendstream endobj\n",
    );
    for at in 0..30_000 {
        let (length, here) = (100_001 + at, format!("{} 0 9", 100_000 + at));
        let first = here.len() - 1;
        let stream = format!(
            "{} 0 obj<</Type/ObjStm/N 1/First {first}/Length {length} 0 R>>stream\n{here}\nendstream endobj\n",
            10 + at
        );
        file.extend(stream.as_bytes());
    }
    file.extend(b"trailer<</Root 1 0 R>>");
    assert_eq!(quick(file, LONGEST).text.trim_end(), "still there");
}
