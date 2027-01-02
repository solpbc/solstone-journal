// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::marker::PhantomData;
use std::path::Path;
use std::sync::OnceLock;

use glob::{MatchOptions, Pattern};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatternRoot {
    Structural,
    DayRooted,
}

pub trait PatternSpec<T: Copy> {
    fn pattern(&self) -> &'static str;
    fn root(&self) -> PatternRoot;
    fn value(&self) -> T;
}

struct CompiledPattern {
    pattern: Pattern,
    prefix: &'static str,
    suffix: &'static str,
    index: usize,
}

pub struct Resolver<T: Copy, P: PatternSpec<T> + 'static> {
    patterns: &'static [P],
    structural: OnceLock<Vec<CompiledPattern>>,
    day_rooted: OnceLock<Vec<CompiledPattern>>,
    marker: PhantomData<T>,
}

impl<T: Copy, P: PatternSpec<T> + 'static> Resolver<T, P> {
    pub const fn new(patterns: &'static [P]) -> Self {
        Self {
            patterns,
            structural: OnceLock::new(),
            day_rooted: OnceLock::new(),
            marker: PhantomData,
        }
    }

    pub fn resolve(&self, rel: &str) -> Option<T> {
        self.resolve_index(rel)
            .map(|index| self.patterns[index].value())
    }

    /// Return the exact specification selected by first-match resolution.
    pub fn resolve_spec(&self, rel: &str) -> Option<&'static P> {
        self.resolve_index(rel).map(|index| &self.patterns[index])
    }

    /// Resolve the first matching row whose additional input condition holds.
    pub fn resolve_spec_where(
        &self,
        rel: &str,
        accepts: impl Fn(&P) -> bool,
    ) -> Option<&'static P> {
        self.matching(rel)
            .map(|index| &self.patterns[index])
            .find(|row| accepts(row))
    }

    fn resolve_index(&self, rel: &str) -> Option<usize> {
        self.matching(rel).next()
    }

    fn matching<'a>(&'a self, rel: &'a str) -> impl Iterator<Item = usize> + 'a {
        let options = MatchOptions {
            case_sensitive: true,
            require_literal_separator: true,
            require_literal_leading_dot: false,
        };
        let rel_path = Path::new(rel);
        self.patterns_for_root(PatternRoot::Structural)
            .iter()
            .chain(self.patterns_for_root(PatternRoot::DayRooted))
            .filter(move |spec| {
                rel.starts_with(spec.prefix)
                    && rel.ends_with(spec.suffix)
                    && spec.pattern.matches_path_with(rel_path, options)
            })
            .map(|spec| spec.index)
    }

    fn patterns_for_root(&self, root: PatternRoot) -> &[CompiledPattern] {
        let cache = match root {
            PatternRoot::Structural => &self.structural,
            PatternRoot::DayRooted => &self.day_rooted,
        };
        cache.get_or_init(|| compile(self.patterns, root))
    }
}

fn compile<T: Copy, P: PatternSpec<T>>(patterns: &[P], root: PatternRoot) -> Vec<CompiledPattern> {
    patterns
        .iter()
        .enumerate()
        .filter(|(_, spec)| spec.root() == root)
        .map(|(index, spec)| CompiledPattern {
            // A case-sensitive match must end with the literal tail of
            // the filename. Leave both separator styles to glob itself.
            prefix: spec
                .pattern()
                .split(['/', '\\', '*', '?', '[', ']'])
                .next()
                .unwrap_or_default(),
            suffix: spec
                .pattern()
                .rsplit(['/', '\\', '*', '?', '[', ']'])
                .next()
                .unwrap_or_default(),
            pattern: Pattern::new(spec.pattern()).expect("pattern should be valid"),
            index,
        })
        .collect()
}

pub fn patterns_for_root<T: Copy, P: PatternSpec<T>>(
    patterns: &[P],
    root: PatternRoot,
) -> impl Iterator<Item = &P> {
    patterns.iter().filter(move |spec| spec.root() == root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_tail_preserves_every_matching_row_in_priority_order() {
        let resolver = Resolver::new(crate::content::INDEX_FAMILY_PATTERNS);
        let all: Vec<_> = resolver
            .patterns_for_root(PatternRoot::Structural)
            .iter()
            .chain(resolver.patterns_for_root(PatternRoot::DayRooted))
            .collect();
        let options = MatchOptions {
            case_sensitive: true,
            require_literal_separator: true,
            require_literal_leading_dot: false,
        };
        for row in crate::content::INDEX_FAMILY_PATTERNS {
            let rel = row
                .pattern()
                .replace("[0-9]", "1")
                .replace("**", "a/b")
                .replace('*', "file")
                .replace('?', "x");
            for path in [&rel, &rel.replace('/', "\\")] {
                let expected: Vec<_> = all
                    .iter()
                    .filter(|spec| spec.pattern.matches_path_with(Path::new(path), options))
                    .map(|spec| spec.index)
                    .collect();
                assert_eq!(
                    resolver.matching(path).collect::<Vec<_>>(),
                    expected,
                    "{path}"
                );
            }
        }
    }
}
