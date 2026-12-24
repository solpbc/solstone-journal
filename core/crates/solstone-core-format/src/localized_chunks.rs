// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A file's indexed English chunks beside the same chunks in the owner's language.

use crate::content::IndexChunk;

/// Built from a source the caller has checked against its index stamp.
pub struct LocalizedChunks(Vec<(String, String)>);

impl LocalizedChunks {
    /// Pair the chunks by position. `None` when the two renderings split differently.
    pub(crate) fn pair(english: Vec<IndexChunk>, shown: Vec<IndexChunk>) -> Option<Self> {
        (english.len() == shown.len()).then(|| {
            Self(
                english
                    .into_iter()
                    .zip(shown)
                    .map(|(a, b)| (a.content.trim().to_owned(), b.content.trim().to_owned()))
                    .collect(),
            )
        })
    }

    /// The localized text of chunk `idx`, when `english` is what that chunk
    /// indexes as and the localized text differs from it.
    #[must_use]
    pub fn get(&self, idx: i64, english: &str) -> Option<&str> {
        let (source, shown) = self.0.get(usize::try_from(idx).ok()?)?;
        (source == english && source != shown).then_some(shown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunks(texts: &[&str]) -> Vec<IndexChunk> {
        texts
            .iter()
            .map(|text| IndexChunk {
                content: (*text).to_owned(),
                occurrence_time_ms: None,
                source: None,
                group_offset_ms: None,
            })
            .collect()
    }

    #[test]
    fn a_chunk_is_translated_only_where_its_indexed_english_matches() {
        let pairs =
            LocalizedChunks::pair(chunks(&["one\n", "same"]), chunks(&["un\n", "same"])).unwrap();
        assert_eq!(pairs.get(0, "one"), Some("un"));
        assert_eq!(pairs.get(0, "changed"), None);
        assert_eq!(pairs.get(1, "same"), None, "nothing to translate");
        assert_eq!(pairs.get(1, "one"), None, "another chunk's text");
        assert_eq!(pairs.get(2, "one"), None);
        assert_eq!(pairs.get(-1, "one"), None);
        assert!(LocalizedChunks::pair(chunks(&["one"]), chunks(&["un", "deux"])).is_none());
    }
}
