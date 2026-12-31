// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use caseless::default_case_fold_str;
use unicode_normalization::UnicodeNormalization;

/// Normalize a query for deterministic ambiguity identity.
///
/// A facet's folder name comes from its title through this, and folder names
/// never change. A test in `solstone-core-facets` holds one in each script.
pub fn normalize_resolution_query(query: &str) -> String {
    let normalized: String = query.nfkc().collect();
    let collapsed = collapse_python_whitespace(&normalized);
    // Python uses full case folding for ambiguity identity; unlike simple lowercase,
    // it handles equivalences such as ß → ss.
    default_case_fold_str(&collapsed)
}

/// The form two spellings of one name share when they differ only by case,
/// accents or spacing. Only the accents written over Latin, Greek and Cyrillic
/// letters go: the vowel signs of other scripts are part of the word.
pub fn name_spelling_key(name: &str) -> String {
    let plain: String = name
        .nfkd()
        .filter(|ch| !matches!(ch, '\u{0300}'..='\u{036F}'))
        .collect();
    let folded: String = default_case_fold_str(&plain).nfc().collect();
    collapse_python_whitespace(&folded)
}

/// A name as a filter box compares it: [`name_spelling_key`], with a curly
/// apostrophe as a straight one and joined or barred letters as plain ones. The
/// page does the same (`filterText` in `convey_copy.js`). It finds a name, and
/// never says that two names are one.
pub fn name_filter_key(name: &str) -> String {
    let mut key = String::with_capacity(name.len());
    for ch in name_spelling_key(name).chars() {
        match ch {
            '‘' | '’' => key.push('\''),
            _ => push_plain_letter(&mut key, ch),
        }
    }
    key
}

/// Add a lower-case letter as people type it on a plain keyboard. These are the
/// letters no accent comes off of.
pub(crate) fn push_plain_letter(text: &mut String, letter: char) {
    let plain = match letter {
        'œ' => "oe",
        'æ' => "ae",
        'þ' => "th",
        'ø' => "o",
        'ł' => "l",
        'đ' | 'ð' => "d",
        'ı' => "i",
        _ => return text.push(letter),
    };
    text.push_str(plain);
}

pub fn matchable_resolution_query(query: &str) -> String {
    let normalized: String = query.nfkc().collect();
    collapse_python_whitespace(&normalized)
}

/// Split a normalized personal name for conservative comparisons. Matching
/// outer words are a reason to check a pair, never proof of identity.
pub fn person_name_parts(normalized: &str) -> Option<(&str, Option<&str>, &str)> {
    let mut words = normalized.split_whitespace();
    let first = words.next()?;
    let second = words.next()?;
    let (middle, last) = match words.next() {
        Some(last) => (Some(second), last),
        None => (None, second),
    };
    let letters = |word: &str| {
        word.chars()
            .all(|c| c.is_alphabetic() || matches!(c, '-' | '’' | '\''))
    };
    if words.next().is_some()
        || [first, last]
            .iter()
            .any(|s| !letters(s) || s.chars().filter(|c| c.is_alphabetic()).count() < 2)
        || middle.is_some_and(|s| {
            let word = s.strip_suffix('.').unwrap_or(s);
            !letters(word) || !word.chars().any(char::is_alphabetic)
        })
    {
        return None;
    }
    Some((first, middle, last))
}

/// The same letters as Han and kana in `solstone-core-format`'s `unspaced`, which
/// this crate doesn't depend on. A test in `solstone-core-entity` compares them.
pub fn is_han_or_kana(ch: char) -> bool {
    matches!(
        ch,
        '\u{3005}'..='\u{3007}'
            | '\u{3041}'..='\u{309f}'
            | '\u{30a1}'..='\u{30fa}'
            | '\u{30fc}'..='\u{30ff}'
            | '\u{31f0}'..='\u{31ff}'
            | '\u{3400}'..='\u{4dbf}'
            | '\u{4e00}'..='\u{9fff}'
            | '\u{f900}'..='\u{faff}'
            | '\u{ff66}'..='\u{ff9f}'
            | '\u{20000}'..='\u{2ee5f}'
            | '\u{2f800}'..='\u{2fa1f}'
            | '\u{30000}'..='\u{3347f}'
    )
}

pub(crate) fn is_han(ch: char) -> bool {
    is_han_or_kana(ch) && !matches!(ch, '\u{3041}'..='\u{31ff}' | '\u{ff66}'..='\u{ff9f}')
}

pub fn is_hangul_syllable(ch: char) -> bool {
    matches!(ch, '\u{ac00}'..='\u{d7a3}')
}

/// Unified kinship, greeting, common-noun, and standalone-title stems excluded
/// from Japanese polite honorific stripping (`さん`, `さま`, `くん`, `ちゃん`, `様`).
const JA_POLITE_BLOCKLIST: &[&str] = &[
    // Kinship / family / pronouns
    "お父",
    "お母",
    "お兄",
    "お姉",
    "お爺",
    "お婆",
    "お祖父",
    "お祖母",
    "お嬢",
    "お坊",
    "お嫁",
    "お婿",
    "お孫",
    "お子",
    "おとう",
    "おかあ",
    "おにい",
    "おねえ",
    "おじい",
    "おばあ",
    "おじ",
    "おば",
    "にい",
    "ねえ",
    "じい",
    "ばあ",
    "とう",
    "かあ",
    "ちち",
    "はは",
    "およめ",
    "おむこ",
    "ご主人",
    "ご主",
    "旦那",
    "あか",
    "みな",
    "たく",
    // Common nouns, greetings, deities, corporate honorifics
    "お客",
    "おきゃく",
    "お巡り",
    "おまわり",
    "お医者",
    "おいしゃ",
    "お神",
    "かみ",
    "ほとけ",
    "お日",
    "おひ",
    "お月",
    "おつき",
    "お星",
    "お天道",
    "てんとう",
    "お姫",
    "おひめ",
    "お殿",
    "おとの",
    "お代官",
    "お偉い",
    "お隣",
    "おとなり",
    "お向かい",
    "ご近所",
    "ご両",
    "ご先祖",
    "お疲れ",
    "ご苦労",
    "ご馳走",
    "おかげ",
    "取引先",
    "担当者",
    "貴社",
    "御社",
    "関係各社",
    // Standalone titles & occupations
    "社長",
    "副社長",
    "取締役",
    "部長",
    "副部長",
    "課長",
    "副課長",
    "係長",
    "次長",
    "専務",
    "常務",
    "会長",
    "副会長",
    "室長",
    "所長",
    "副所長",
    "店長",
    "副店長",
    "院長",
    "副院長",
    "先生",
    "教授",
    "准教授",
    "博士",
    "先輩",
    "医者",
    "店員",
    "大家",
    "車掌",
    "運転手",
    "警察",
    "警官",
    "職人",
    "大工",
    "花屋",
    "八百屋",
    "魚屋",
    "肉屋",
    "本屋",
    "パン屋",
];

/// Korean role-title suffixes (without `-님`) used structurally to keep ALL
/// role-titled Korean forms (`선생님`, `대표이사님`, `김서연 과장님`, etc.) out of
/// Layer A polite stripping. Ordered longest-first.
const KO_ROLE_TITLES: &[&str] = &[
    "대표이사",
    "전무이사",
    "상무이사",
    "부사장",
    "부회장",
    "부팀장",
    "부원장",
    "본부장",
    "지점장",
    "매니저",
    "선생",
    "교수",
    "박사",
    "회장",
    "대표",
    "사장",
    "이사",
    "전무",
    "상무",
    "부장",
    "차장",
    "과장",
    "팀장",
    "실장",
    "원장",
    "대리",
    "주임",
    "선배",
    "프로",
];

/// Korean kinship, generic-role, and occupation stems excluded from Layer A
/// polite stripping (`님`, `씨`).
const KO_POLITE_BLOCKLIST: &[&str] = &[
    "부모",
    "어머",
    "아버",
    "할머",
    "할아버",
    "외할머",
    "외할아버",
    "아드",
    "사모",
    "후배",
    "고객",
    "하느",
    "하나",
    "부처",
    "신부",
    "목사",
    "수녀",
    "관장",
    "의장",
    "국장",
    "처장",
    "소장",
    "점장",
    "작가",
    "감독",
    "기자",
    "변호사",
    "의사",
    "간호사",
    "약사",
    "판사",
    "검사",
    "코치",
    "강사",
    "트레이너",
    "디자이너",
    "개발자",
    "기획자",
    "담당자",
    "관리자",
    "운영자",
    "사용자",
    "작성자",
    "회원",
    "유저",
    "아저",
    "아주머",
    "아가",
    "새댁",
    "도련",
    "서방",
    "처남",
    "동서",
    "며느",
];

/// Japanese role titles for Layer B (Person-only review hints, duplicate
/// suggestions, and conflicting-title veto). Ordered longest-first.
const JA_TITLE_SUFFIXES: &[&str] = &[
    "副社長",
    "副部長",
    "副課長",
    "副会長",
    "副院長",
    "副店長",
    "副所長",
    "取締役",
    "准教授",
    "先生",
    "部長",
    "課長",
    "社長",
    "係長",
    "次長",
    "専務",
    "常務",
    "会長",
    "室長",
    "所長",
    "店長",
    "院長",
    "教授",
    "博士",
    "先輩",
];

/// Japanese department, organization, academic degree, and title-modifier
/// suffixes blocked via `ends_with` from Layer B title stripping.
const JA_TITLE_STEM_BLOCKLIST: &[&str] = &[
    "営業",
    "開発",
    "人事",
    "総務",
    "経理",
    "法務",
    "広報",
    "企画",
    "財務",
    "製造",
    "生産",
    "品質",
    "技術",
    "研究",
    "購買",
    "調達",
    "物流",
    "情報",
    "管理",
    "運営",
    "経営",
    "事業",
    "本部",
    "支社",
    "支店",
    "工場",
    "店舗",
    "病院",
    "医院",
    "学校",
    "大学",
    "学院",
    "高校",
    "中学",
    "小学",
    "教室",
    "委員",
    "実行",
    "準備",
    "自治",
    "生徒",
    "町内",
    "組合",
    "協会",
    "連盟",
    "学会",
    "議会",
    "内閣",
    "大臣",
    "官房",
    "事務",
    "編集",
    "制作",
    "製作",
    "放送",
    "報道",
    "警察",
    "消防",
    "防衛",
    "外務",
    "文部",
    "厚生",
    "農林",
    "経済",
    "国土",
    "環境",
    "医学",
    "工学",
    "理学",
    "文学",
    "法学",
    "薬学",
    "農学",
    "経済学",
    "教育学",
    "名誉",
    "特任",
    "客員",
    "非常勤",
    "専任",
    "主任",
    "担当",
    "責任",
    "代表",
    "次期",
    "常任",
    "特別",
    "臨時",
    "代理",
    "補佐",
    "顧問",
    "相談役",
    "監査",
    "執行",
    "副",
];

/// Korean department, organization, and title-modifier suffixes blocked via
/// `ends_with` from Layer B `-님` title stripping.
const KO_TITLE_STEM_BLOCKLIST: &[&str] = &[
    "영업",
    "개발",
    "마케팅",
    "인사",
    "총무",
    "재무",
    "회계",
    "법무",
    "기획",
    "홍보",
    "디자인",
    "운영",
    "관리",
    "연구",
    "기술",
    "품질",
    "생산",
    "제조",
    "구매",
    "물류",
    "고객",
    "서비스",
    "제품",
    "사업",
    "전략",
    "데이터",
    "보안",
    "인프라",
    "플랫폼",
    "네트워크",
    "시스템",
    "한국",
    "서울",
    "부산",
    "회사",
    "우리",
    "학생",
    "동창",
    "동호",
    "위원회",
    "임시",
    "비상",
    "공동",
    "단독",
    "총괄",
    "사외",
    "사내",
    "수석",
    "책임",
    "선임",
    "전임",
    "명예",
    "석좌",
    "객원",
    "초빙",
    "겸임",
    "신임",
    "담임",
    "학원",
    "학교",
    "병원",
    "약국",
    "가게",
    "식당",
    "매장",
    "지점",
    "본부",
    "부서",
    "센터",
    "연구소",
    "대학교",
    "대학",
];

fn trim_single_trailing_space(value: &str) -> (&str, bool) {
    match value.strip_suffix(' ') {
        Some(trimmed) => (trimmed, true),
        None => (value, false),
    }
}

fn valid_polite_stem(stem: &str) -> bool {
    stem.chars().count() >= 2 && !stem.ends_with(['っ', 'ッ'])
}

/// Layer A: strip one pure Japanese or Korean polite honorific (`さん`, `さま`,
/// `くん`, `ちゃん`, `様`, `님`, `씨`) from a `normalize_resolution_query`-normalized
/// string. Never strips role titles, bare Korean titles, Chinese `君`/`氏`, or
/// 1-character stems.
pub fn strip_polite_honorific_normalized(normalized: &str) -> Option<&str> {
    if normalized.is_ascii() {
        return None;
    }
    for suffix in ["ちゃん", "さん", "さま", "くん", "様"] {
        let Some(raw_stem) = normalized.strip_suffix(suffix) else {
            continue;
        };
        let (stem, _) = trim_single_trailing_space(raw_stem);
        if !valid_polite_stem(stem) {
            return None;
        }
        if suffix == "様" {
            if !stem.chars().any(is_han_or_kana) {
                return None;
            }
        } else if !stem
            .chars()
            .any(|ch| is_han_or_kana(ch) || is_hangul_syllable(ch) || ch.is_alphabetic())
        {
            return None;
        }
        if JA_POLITE_BLOCKLIST.contains(&stem) {
            return None;
        }
        // Structural exclusion: any stem ending in a Japanese role title stays
        // out of Layer A (`長谷川社長様`, `長谷川部長さん`, `営業部長様`).
        if JA_TITLE_SUFFIXES.iter().any(|title| stem.ends_with(title)) {
            return None;
        }
        return Some(stem);
    }
    for suffix in ["님", "씨"] {
        let Some(raw_stem) = normalized.strip_suffix(suffix) else {
            continue;
        };
        let (stem, _) = trim_single_trailing_space(raw_stem);
        if !valid_polite_stem(stem) {
            return None;
        }
        if !stem
            .chars()
            .any(|ch| is_hangul_syllable(ch) || ch.is_ascii_alphabetic())
        {
            return None;
        }
        // Structural exclusion: any stem ending in a Korean role title stays
        // out of Layer A (`선생님`, `대표이사님`, `김서연 과장님`, `부사장님`).
        if suffix == "님" && KO_ROLE_TITLES.iter().any(|title| stem.ends_with(title)) {
            return None;
        }
        if KO_POLITE_BLOCKLIST.contains(&stem) {
            return None;
        }
        return Some(stem);
    }
    None
}

/// Written base of a `normalize_resolution_query`-normalized name after Layer A
/// polite honorific stripping, or the normalized string itself.
pub fn polite_base_normalized(normalized: &str) -> &str {
    strip_polite_honorific_normalized(normalized).unwrap_or(normalized)
}

/// Whether two raw names differ as written yet share the same Layer A written
/// polite base (so at least one side stripped a polite honorific).
pub fn polite_names_match(name_a: &str, name_b: &str) -> bool {
    let norm_a = normalize_resolution_query(name_a);
    let norm_b = normalize_resolution_query(name_b);
    if norm_a.is_empty() || norm_b.is_empty() || norm_a == norm_b {
        return false;
    }
    polite_base_normalized(&norm_a) == polite_base_normalized(&norm_b)
}

/// Whether a raw name carries a Layer A polite honorific.
pub fn has_polite_honorific(name: &str) -> bool {
    let normalized = normalize_resolution_query(name);
    strip_polite_honorific_normalized(&normalized).is_some()
}

/// Raw role-title suffix parser without the Layer B positive-suggestion
/// department/modifier blocklist. Drives the global mismatch and conflict
/// vetoes (`has_role_title_mismatch`, `honorific_titles_conflict`) so
/// department-qualified titles (`네이버 개발팀장님`, `김민수 영업팀장님`,
/// `長谷川 営業部長`, `長谷川営業課長`), space-before-`님` Korean titles
/// (`네이버 대표 님`, `김서연 과장 님`), and unspaced Latin+Korean `-님`
/// titles (`Google대표님`, `Alice과장님`) cannot bypass heuristic, first-word,
/// near-spelling, or fuzzy vetoes.
///
/// Returns `(written_stem, canonical_role, is_korean, stem_spaced_from_title)`.
fn parse_role_title_suffix_normalized(
    normalized: &str,
) -> Option<(&str, &'static str, bool, bool)> {
    if normalized.is_ascii() {
        return None;
    }
    // Allow peeling one trailing Japanese polite suffix (`様`/`さん`/`さま`)
    // before matching a role title so double-honorific forms (`長谷川社長様` vs
    // `長谷川副社長様`, `長谷川部長さん` vs `長谷川副部長さん`) still parse as
    // conflicting titles and are vetoed across heuristic/fuzzy matchers.
    let ja_candidate = ["様", "さん", "さま"]
        .iter()
        .find_map(|polite| normalized.strip_suffix(polite))
        .map(|raw| trim_single_trailing_space(raw).0)
        .unwrap_or(normalized);
    for &title in JA_TITLE_SUFFIXES {
        let Some(raw_stem) = ja_candidate.strip_suffix(title) else {
            continue;
        };
        let (stem, spaced) = trim_single_trailing_space(raw_stem);
        if !valid_polite_stem(stem)
            || !stem
                .chars()
                .any(|ch| is_han_or_kana(ch) || ch.is_alphabetic())
        {
            return None;
        }
        return Some((stem, title, false, spaced));
    }
    // Peel trailing Korean `"님"` + optional single space before matching
    // `KO_ROLE_TITLES` so both `"김서연 과장님"` and `"김서연 과장 님"` (plus
    // unspaced Latin+Korean veto forms like `"Google대표님"`) parse uniformly.
    if let Some(before_nim) = normalized.strip_suffix('님') {
        let (ko_candidate, _) = trim_single_trailing_space(before_nim);
        for &role in KO_ROLE_TITLES {
            let Some(raw_stem) = ko_candidate.strip_suffix(role) else {
                continue;
            };
            let (stem, spaced) = trim_single_trailing_space(raw_stem);
            if !valid_polite_stem(stem)
                || !stem
                    .chars()
                    .any(|ch| is_hangul_syllable(ch) || ch.is_alphabetic())
            {
                return None;
            }
            return Some((stem, role, true, spaced));
        }
    }
    None
}

fn stem_matches_or_extends_base(stem: &str, base: &str) -> bool {
    if stem == base {
        return true;
    }
    if base.is_empty() {
        return false;
    }
    if let Some(rest) = stem.strip_prefix(base) {
        if rest.starts_with(char::is_whitespace) {
            return true;
        }
        if base.chars().count() >= 2
            && (base
                .chars()
                .any(|ch| is_han_or_kana(ch) || is_hangul_syllable(ch))
                || rest
                    .chars()
                    .next()
                    .is_some_and(|ch| is_han_or_kana(ch) || is_hangul_syllable(ch)))
        {
            return true;
        }
    }
    false
}

fn role_title_stems_conflict(base_a: &str, is_ko_a: bool, base_b: &str, is_ko_b: bool) -> bool {
    if stem_matches_or_extends_base(base_a, base_b) || stem_matches_or_extends_base(base_b, base_a)
    {
        return true;
    }
    let stripped_a = strip_department_modifiers_normalized(base_a, is_ko_a);
    let stripped_b = strip_department_modifiers_normalized(base_b, is_ko_b);
    (stripped_a != base_a || stripped_b != base_b)
        && (stem_matches_or_extends_base(stripped_a, stripped_b)
            || stem_matches_or_extends_base(stripped_b, stripped_a))
}

/// Layer B: strip one Japanese role title or Korean `-님` role title from a
/// `normalize_resolution_query`-normalized string, returning `(written_base, canonical_role)`.
/// Bare Korean titles without `-님`, Latin-only Japanese-titled forms,
/// department/org/degree prefixes, and 1-char stems return `None`.
pub fn strip_title_suffix_normalized(normalized: &str) -> Option<(&str, &'static str)> {
    let (stem, role, is_korean, spaced) = parse_role_title_suffix_normalized(normalized)?;
    if is_korean {
        if !spaced && !stem.chars().any(is_hangul_syllable) {
            return None;
        }
    } else if !stem.chars().any(is_han_or_kana) {
        return None;
    }
    let blocked = if is_korean {
        KO_TITLE_STEM_BLOCKLIST
            .iter()
            .any(|blocked| stem.ends_with(blocked))
    } else {
        JA_TITLE_STEM_BLOCKLIST
            .iter()
            .any(|blocked| stem.ends_with(blocked))
    };
    if blocked {
        return None;
    }
    Some((stem, role))
}

/// Written base and optional canonical role title of a normalized `Person` name.
pub fn person_name_base_and_title_normalized(normalized: &str) -> (&str, Option<&'static str>) {
    if let Some((base, role)) = strip_title_suffix_normalized(normalized) {
        return (base, Some(role));
    }
    (polite_base_normalized(normalized), None)
}

/// Raw role-title parser for defensive conflict/mismatch vetoes: covers
/// Japanese titles, Korean `-님` titles, and space-separated bare Korean role
/// titles (`Alice Smith 과장`, `김민수 과장` vs `김민수 부장`). Never used for
/// positive Layer B suggestions (`strip_title_suffix_normalized`).
fn parse_any_role_title_for_veto_normalized(
    normalized: &str,
) -> Option<(&str, &'static str, bool)> {
    parse_role_title_suffix_normalized(normalized)
        .map(|(stem, role, is_korean, _)| (stem, role, is_korean))
        .or_else(|| {
            parse_bare_korean_role_title_normalized(normalized)
                .map(|(stem, role)| (stem, role, true))
        })
}

/// Whether two raw names carry conflicting role titles on the same or
/// department-extended written base (`田中部長` vs `田中課長`,
/// `김민수 부장님` vs `김민수 본부장님`, `김민수 과장` vs `김민수 부장`,
/// `김민수 영업팀장님` vs `김민수 영업부장님`,
/// `김민수 영업팀장님` vs `김민수 개발부장님`, `長谷川営業部長` vs `長谷川開発課長`).
pub fn honorific_titles_conflict(name_a: &str, name_b: &str) -> bool {
    let norm_a = normalize_resolution_query(name_a);
    let norm_b = normalize_resolution_query(name_b);
    let (Some((base_a, role_a, is_ko_a)), Some((base_b, role_b, is_ko_b))) = (
        parse_any_role_title_for_veto_normalized(&norm_a),
        parse_any_role_title_for_veto_normalized(&norm_b),
    ) else {
        return false;
    };
    role_a != role_b && role_title_stems_conflict(base_a, is_ko_a, base_b, is_ko_b)
}

/// Whether two raw names have a role-title mismatch that must veto automatic
/// heuristic/fuzzy/first-word matching: either conflicting titles on the same
/// or department-extended base (`田中部長` vs `田中課長`, `長谷川営業部長` vs
/// `長谷川開発課長`, `Toyota 社長` vs `Toyota 副社長`, `김민수 과장` vs `김민수 부장`)
/// OR one side carrying a role title over the other side's bare/polite base
/// (`네이버` vs `네이버 개발팀장님`, `Toyota` vs `Toyota 社長`,
/// `Alice Smith` vs `Alice Smith 部長`, `Alice Smith` vs `Alice Smith 과장`).
pub fn has_role_title_mismatch(name_a: &str, name_b: &str) -> bool {
    let norm_a = normalize_resolution_query(name_a);
    let norm_b = normalize_resolution_query(name_b);
    if norm_a.is_empty() || norm_b.is_empty() {
        return false;
    }
    match (
        parse_any_role_title_for_veto_normalized(&norm_a),
        parse_any_role_title_for_veto_normalized(&norm_b),
    ) {
        (Some((base_a, role_a, is_ko_a)), Some((base_b, role_b, is_ko_b))) => {
            role_a != role_b && role_title_stems_conflict(base_a, is_ko_a, base_b, is_ko_b)
        }
        (Some((base_a, _, _)), None) => {
            stem_matches_or_extends_base(base_a, polite_base_normalized(&norm_b))
        }
        (None, Some((base_b, _, _))) => {
            stem_matches_or_extends_base(base_b, polite_base_normalized(&norm_a))
        }
        (None, None) => false,
    }
}

/// Candidate-level role-title mismatch check across all of a candidate's
/// `name` and `aka` forms:
/// - Always vetoes when `query` carries a role title that conflicts with any
///   form of the candidate (preserving `{ name: "田中", aka: ["田中部長"] }`
///   vs `"田中課長"`).
/// - When `query` carries a role title and NO form conflicts, vetoes a bare
///   form on the candidate ONLY if no form on the candidate already carries
///   that same role title on a matching stem (so after an owner-approved merge
///   produces `{ name: "김서연", aka: ["김서연 과장님"] }` or
///   `{ name: "田中", aka: ["田中部長"] }`, spacing/bare variants of that same
///   title like `"김서연과장님"`, `"김서연 과장"`, or `"田中 部長"` are not
///   vetoed, while bare-only candidates like `"네이버"` vs `"네이버 개발팀장님"`
///   remain vetoed).
/// - When `query` carries NO role title, vetoes a titled form on the candidate
///   ONLY if the candidate does not already hold an untitled (bare/polite) form
///   covering the same base (so bare heuristic queries like `"Minsu"` or
///   `"長谷川健"` still match `{ name: "Minsu Kim", aka: ["Minsu Kim 과장님"] }`
///   while bare queries against title-only candidates remain vetoed).
pub fn candidate_has_role_title_mismatch(query: &str, candidate_forms: &[String]) -> bool {
    let norm_query = normalize_resolution_query(query);
    if norm_query.is_empty() {
        return false;
    }
    if let Some((q_base, q_role, q_is_ko)) = parse_any_role_title_for_veto_normalized(&norm_query) {
        let mut has_bare_mismatch = false;
        let mut has_matching_title_form = false;
        for form in candidate_forms {
            let norm_form = normalize_resolution_query(form);
            if norm_form.is_empty() {
                continue;
            }
            if let Some((f_base, f_role, f_is_ko)) =
                parse_any_role_title_for_veto_normalized(&norm_form)
            {
                if role_title_stems_conflict(q_base, q_is_ko, f_base, f_is_ko) {
                    if f_role != q_role {
                        return true;
                    }
                    has_matching_title_form = true;
                }
            } else if stem_matches_or_extends_base(q_base, polite_base_normalized(&norm_form)) {
                has_bare_mismatch = true;
            }
        }
        return has_bare_mismatch && !has_matching_title_form;
    }
    let query_base = polite_base_normalized(&norm_query);
    let mut has_titled_mismatch = false;
    let mut has_covering_bare_form = false;
    for form in candidate_forms {
        let norm_form = normalize_resolution_query(form);
        if norm_form.is_empty() {
            continue;
        }
        if let Some((form_base, _, _)) = parse_any_role_title_for_veto_normalized(&norm_form) {
            if stem_matches_or_extends_base(form_base, query_base) {
                has_titled_mismatch = true;
            }
        } else {
            let bare_base = polite_base_normalized(&norm_form);
            if stem_matches_or_extends_base(bare_base, query_base)
                || stem_matches_or_extends_base(query_base, bare_base)
            {
                has_covering_bare_form = true;
            }
        }
    }
    has_titled_mismatch && !has_covering_bare_form
}

/// Whether two distinct raw `Person` names share the same written base without
/// conflicting titles (used strictly for `Person`-only review hints and
/// owner-approved duplicate suggestions).
pub fn person_title_variant_compatible(name_a: &str, name_b: &str) -> bool {
    let norm_a = normalize_resolution_query(name_a);
    let norm_b = normalize_resolution_query(name_b);
    if norm_a.is_empty() || norm_b.is_empty() || norm_a == norm_b {
        return false;
    }
    let (base_a, role_a) = person_name_base_and_title_normalized(&norm_a);
    let (base_b, role_b) = person_name_base_and_title_normalized(&norm_b);
    base_a == base_b && !matches!((role_a, role_b), (Some(a), Some(b)) if a != b)
}

/// Specificity rank for preferring bare names over polite-suffixed names over
/// titled names (`0` = bare, `1` = polite honorific, `2` = role title).
pub fn honorific_specificity(name: &str) -> u8 {
    let normalized = normalize_resolution_query(name);
    if strip_title_suffix_normalized(&normalized).is_some() {
        2
    } else if strip_polite_honorific_normalized(&normalized).is_some() {
        1
    } else {
        0
    }
}

/// Whole-journal index of Japanese/Korean role-titled `Person` stems for
/// detecting conflicting role titles on the same or department-extended base
/// (aligned with `parse_role_title_suffix_normalized` and
/// `stem_matches_or_extends_base`).
#[derive(Clone, Debug, Default)]
pub struct ConflictingTitleIndex {
    entries: Vec<(String, &'static str)>,
}

impl ConflictingTitleIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Recorded `(normalized_stem, canonical_role)` pairs.
    pub fn entries(&self) -> &[(String, &'static str)] {
        &self.entries
    }

    /// Record one raw `Person` written name or alias.
    pub fn record_form(&mut self, raw: &str) {
        let norm = normalize_resolution_query(raw);
        if let Some((stem, role, _)) = parse_any_role_title_for_veto_normalized(&norm) {
            let entry = (stem.to_owned(), role);
            if !self.entries.contains(&entry) {
                self.entries.push(entry);
            }
        }
    }

    /// Whether two or more recorded `Person` forms carry distinct role titles
    /// whose raw stems match or extend `base` (e.g. `田中営業部長` +
    /// `田中営業課長` or `田中部長` + `田中課長` conflict on `田中`;
    /// `김민수 영업팀장님` + `김민수 개발부장님` conflict on `김민수`).
    pub fn conflicts_with_base(&self, base: &str) -> bool {
        if base.is_empty() || self.entries.len() < 2 {
            return false;
        }
        let mut first_role: Option<&'static str> = None;
        for (stem, role) in &self.entries {
            if stem_matches_or_extends_base(stem, base) {
                match first_role {
                    None => first_role = Some(*role),
                    Some(prev) if prev != *role => return true,
                    Some(_) => {}
                }
            }
        }
        false
    }
}

fn strip_department_modifiers_normalized(mut stem: &str, is_korean: bool) -> &str {
    let blocklist = if is_korean {
        KO_TITLE_STEM_BLOCKLIST
    } else {
        JA_TITLE_STEM_BLOCKLIST
    };
    loop {
        let mut stripped = false;
        for &word in blocklist {
            if let Some(raw_rest) = stem.strip_suffix(word) {
                let (rest, _) = trim_single_trailing_space(raw_rest);
                if valid_polite_stem(rest) {
                    stem = rest;
                    stripped = true;
                    break;
                }
            }
        }
        if !stripped {
            break;
        }
    }
    stem
}

fn parse_bare_korean_role_title_normalized(normalized: &str) -> Option<(&str, &'static str)> {
    if normalized.is_ascii() {
        return None;
    }
    for &title in KO_ROLE_TITLES {
        let Some(raw_stem) = normalized.strip_suffix(title) else {
            continue;
        };
        let (stem, spaced) = trim_single_trailing_space(raw_stem);
        if spaced
            && valid_polite_stem(stem)
            && stem
                .chars()
                .any(|ch| is_hangul_syllable(ch) || ch.is_alphabetic())
        {
            return Some((stem, title));
        }
    }
    None
}

/// Strip a trailing space-separated bare Korean role title (`과장`, `팀장`,
/// `부장`, etc., without `-님`) from a normalized string when the remaining stem
/// is a valid >= 2-char base. Used only for defensive owner/colleague guards
/// (`insert_person_guard_bases`, `JournalOwner::sounds_like`), never for
/// automatic matching or Layer B suggestions.
pub fn strip_bare_korean_role_title_normalized(normalized: &str) -> Option<&str> {
    parse_bare_korean_role_title_normalized(normalized).map(|(stem, _)| stem)
}

/// Add all guard bases for a non-principal `Person` name or alias so owner
/// polite-honorific matching never swallows a colleague sharing that base
/// (e.g., `"김민수 과장"`, `"Alice Smith 과장"`, `"Alice Smith 영업과장님"`,
/// `"長谷川 健太郎営業部長"`).
pub fn insert_person_guard_bases(out: &mut std::collections::HashSet<String>, name: &str) {
    let norm = normalize_resolution_query(name);
    if norm.is_empty() {
        return;
    }
    let polite_base = polite_base_normalized(&norm).to_owned();
    let (title_base, _) = person_name_base_and_title_normalized(&norm);
    let title_base = title_base.to_owned();
    if let Some((raw_stem, _, is_korean, _)) = parse_role_title_suffix_normalized(&norm) {
        let stripped = strip_department_modifiers_normalized(raw_stem, is_korean);
        out.insert(raw_stem.to_owned());
        out.insert(stripped.to_owned());
    }
    if let Some(bare_ko_stem) = strip_bare_korean_role_title_normalized(&norm) {
        let stripped = strip_department_modifiers_normalized(bare_ko_stem, true);
        out.insert(bare_ko_stem.to_owned());
        out.insert(stripped.to_owned());
    }
    if let Some(first) = norm.split_whitespace().next()
        && first.chars().count() >= 2
    {
        out.insert(first.to_owned());
    }
    out.insert(polite_base);
    out.insert(title_base);
    out.insert(norm);
}

fn collapse_python_whitespace(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut pending_space = false;

    for ch in value.chars() {
        if is_python_regex_whitespace(ch) {
            pending_space = !output.is_empty();
        } else {
            if pending_space {
                output.push(' ');
                pending_space = false;
            }
            output.push(ch);
        }
    }

    output
}

// Python re.sub(r"\s+", ...) includes U+001C–U+001F, which char::is_whitespace()
// excludes. This exact table also covers Python's Unicode separators so identities do not drift.
fn is_python_regex_whitespace(ch: char) -> bool {
    matches!(
        ch,
        '\u{09}'..='\u{0D}'
            | '\u{1C}'..='\u{20}'
            | '\u{85}'
            | '\u{A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'..='\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
    )
}

#[cfg(test)]
mod tests {
    use super::{
        ConflictingTitleIndex, insert_person_guard_bases, is_python_regex_whitespace,
        matchable_resolution_query, name_filter_key, name_spelling_key, normalize_resolution_query,
        strip_bare_korean_role_title_normalized,
    };

    #[test]
    fn python_regex_whitespace_table_is_exact() {
        for cp in 0u32..=0x10FFFF {
            let Some(ch) = char::from_u32(cp) else {
                continue;
            };
            let expected = matches!(
                ch,
                '\u{09}'..='\u{0D}'
                    | '\u{1C}'..='\u{20}'
                    | '\u{85}'
                    | '\u{A0}'
                    | '\u{1680}'
                    | '\u{2000}'..='\u{200A}'
                    | '\u{2028}'..='\u{2029}'
                    | '\u{202F}'
                    | '\u{205F}'
                    | '\u{3000}'
            );
            assert_eq!(is_python_regex_whitespace(ch), expected, "U+{cp:04X}");
        }
    }

    #[test]
    fn python_regex_whitespace_collapses_c0_separators() {
        for ch in ['\u{1C}', '\u{1D}', '\u{1E}', '\u{1F}'] {
            assert!(is_python_regex_whitespace(ch));
        }
        assert_eq!(normalize_resolution_query("A\u{1C}B"), "a b");
    }

    #[test]
    fn a_name_is_the_same_name_without_its_case_accents_or_spacing() {
        let same = |a: &str, b: &str| name_spelling_key(a) == name_spelling_key(b);
        assert!(same("  josé   NÚÑEZ ", "Jose Nunez"));
        assert!(same("Straße", "STRASSE"));
        assert!(!same("Ada", "Ada Reyes"));
        // These marks change the word.
        assert!(!same("कमल", "कमला"));
        assert!(!same("がく", "かく"));
    }

    #[test]
    fn a_name_is_found_by_its_plain_letters() {
        let finds =
            |typed: &str, name: &str| name_filter_key(name).contains(&name_filter_key(typed));
        assert!(finds("jose", "José Núñez"));
        assert!(finds("JOSÉ", "Jose"));
        assert!(finds("o'brien", "Siobhán O’Brien"));
        assert!(finds("coeur", "Sacré-Cœur"));
        assert!(finds("soren", "Søren"));
        assert!(finds("yildiz", "Yıldız"));
        assert!(finds("strasse", "Straße"));
        assert!(finds("gudrun thorsdottir", "Guðrún Þórsdóttir"));
        assert!(!finds("か", "がく"));
        assert!(!finds("कमला", "कमल"));
    }

    #[test]
    fn matchable_resolution_query_normalizes_without_case_folding() {
        assert_eq!(matchable_resolution_query("  ﬁ  Straße  "), "fi Straße");
    }

    #[test]
    fn layer_a_polite_honorifics_strip_only_valid_polite_stems() {
        use super::{
            has_polite_honorific, honorific_specificity, polite_base_normalized,
            polite_names_match, strip_polite_honorific_normalized,
        };

        for (input, expected) in [
            ("田中さん", "田中"),
            ("田中さま", "田中"),
            ("田中様", "田中"),
            ("けんじくん", "けんじ"),
            ("みきちゃん", "みき"),
            ("aliceさん", "alice"),
            ("김서연님", "김서연"),
            ("김서연 님", "김서연"),
            ("박지은 씨", "박지은"),
            ("서연님", "서연"),
            ("alice님", "alice"),
        ] {
            let norm = normalize_resolution_query(input);
            assert_eq!(
                strip_polite_honorific_normalized(&norm),
                Some(expected),
                "input={input}"
            );
            assert_eq!(polite_base_normalized(&norm), expected, "input={input}");
            assert!(has_polite_honorific(input), "input={input}");
            assert_eq!(honorific_specificity(input), 1, "input={input}");
            assert!(polite_names_match(expected, input), "{expected} vs {input}");
        }

        // Identical single-word names must not count as polite matches.
        assert!(!polite_names_match("Ada", "Ada"));
        assert!(!polite_names_match("田中", "田中"));

        // Role titles, bare Korean titles, 1-char stems, Chinese names, and unified exclusions stay untouched.
        for blocked in [
            "田中部長",
            "高橋課長",
            "鈴木先生",
            "김서연 과장님",
            "김서연 팀장님",
            "김 과장님",
            "대표이사님",
            "전무이사님",
            "부사장님",
            "영업팀장님",
            "선생님",
            "사장님",
            "맥북 프로",
            "클로드 프로",
            "패키지 매니저",
            "카카오 대리",
            "사무실 이사",
            "김민수 과장",
            "奥さん",
            "皆さん",
            "多様",
            "김님",
            "김씨",
            "손님",
            "张君",
            "王君",
            "源氏",
            "お母さん",
            "お母様",
            "お嬢様",
            "社長様",
            "部長様",
            "先生様",
            "お客様",
            "たくさん",
            "おっさん",
            "あかちゃん",
            "お疲れ様",
            "ご苦労様",
            "社長さん",
            "長谷川社長様",
            "長谷川副社長様",
            "長谷川部長さん",
            "営業部長様",
            "부모님",
            "고객님",
            "아저씨",
            "할아버님",
            "사모님",
        ] {
            let norm = normalize_resolution_query(blocked);
            assert_eq!(
                strip_polite_honorific_normalized(&norm),
                None,
                "must not strip polite from {blocked}"
            );
            assert!(!has_polite_honorific(blocked), "blocked={blocked}");
        }
    }

    #[test]
    fn layer_b_role_titles_strip_conflict_and_guard_departments() {
        use super::{
            has_role_title_mismatch, honorific_specificity, honorific_titles_conflict,
            person_title_variant_compatible, strip_title_suffix_normalized,
        };

        for (input, expected_base, expected_role) in [
            ("田中部長", "田中", "部長"),
            ("高橋課長", "高橋", "課長"),
            ("鈴木先生", "鈴木", "先生"),
            ("山田副社長", "山田", "副社長"),
            ("長谷川副部長", "長谷川", "副部長"),
            ("長谷川副課長", "長谷川", "副課長"),
            ("김서연 과장님", "김서연", "과장"),
            ("김서연 팀장님", "김서연", "팀장"),
            ("김서연과장님", "김서연", "과장"),
            ("김민수 부사장님", "김민수", "부사장"),
            ("김민수 대표이사님", "김민수", "대표이사"),
            ("김민수 부팀장님", "김민수", "부팀장"),
            ("김민수 부회장님", "김민수", "부회장"),
        ] {
            let norm = normalize_resolution_query(input);
            assert_eq!(
                strip_title_suffix_normalized(&norm),
                Some((expected_base, expected_role)),
                "input={input}"
            );
            assert_eq!(honorific_specificity(input), 2, "input={input}");
            assert!(
                has_role_title_mismatch(expected_base, input),
                "{expected_base} vs {input}"
            );
            assert!(
                person_title_variant_compatible(expected_base, input),
                "{expected_base} vs {input}"
            );
        }

        for rejected in [
            "맥북 프로",
            "김민수 과장",
            "営業部長",
            "第一営業部長",
            "田中営業部長",
            "人事課長",
            "医学博士",
            "영업팀장님",
            "김민수 영업팀장님",
            "대표이사님",
            "전무이사님",
            "부사장님",
            "김 과장님",
        ] {
            let norm = normalize_resolution_query(rejected);
            assert_eq!(
                strip_title_suffix_normalized(&norm),
                None,
                "must not strip title from {rejected}"
            );
        }

        for (a, b) in [
            ("田中部長", "田中課長"),
            ("長谷川副部長", "長谷川部長"),
            ("長谷川副課長", "長谷川課長"),
            ("長谷川社長", "長谷川副社長"),
            ("長谷川社長様", "長谷川副社長様"),
            ("長谷川部長さん", "長谷川副部長さん"),
            ("佐々木教授", "佐々木准教授"),
            ("김민수 부장님", "김민수 본부장님"),
            ("김민수 부사장님", "김민수 사장님"),
            ("김민수 대표이사님", "김민수 이사님"),
            ("김민수 부팀장님", "김민수 팀장님"),
            ("김민수 부회장님", "김민수 회장님"),
            ("김민수 영업팀장님", "김민수 영업부장님"),
            ("김민수 해외영업팀장님", "김민수 해외영업부장님"),
            ("김민수 영업팀장님", "김민수 개발부장님"),
            ("長谷川営業部長", "長谷川営業課長"),
            ("長谷川営業部長", "長谷川開発課長"),
            ("長谷川 営業部長", "長谷川 営業課長"),
            ("Toyota 社長", "Toyota 副社長"),
            ("Google営業部長", "Google開発課長"),
        ] {
            assert!(honorific_titles_conflict(a, b), "{a} vs {b}");
            assert!(has_role_title_mismatch(a, b), "{a} vs {b}");
            assert!(!person_title_variant_compatible(a, b), "{a} vs {b}");
        }

        // Standalone department titles with no person stem must not falsely conflict.
        assert!(!honorific_titles_conflict("영업팀장님", "개발부장님"));
        assert!(!honorific_titles_conflict("営業部長", "開発課長"));

        // Department-qualified and Latin+Japanese role titles are rejected from positive
        // Layer B suggestions yet MUST still trigger `has_role_title_mismatch` against bare/polite bases.
        for (bare, titled) in [
            ("네이버", "네이버 개발팀장님"),
            ("김민수", "김민수 영업팀장님"),
            ("長谷川", "長谷川 営業部長"),
            ("長谷川", "長谷川営業部長"),
            ("Toyota", "Toyota 社長"),
            ("Google", "Google社長"),
            ("Google", "Google営業部長"),
            ("Alice Smith", "Alice Smith 部長"),
        ] {
            assert!(has_role_title_mismatch(bare, titled), "{bare} vs {titled}");
            assert!(has_role_title_mismatch(titled, bare), "{titled} vs {bare}");
            assert!(
                !person_title_variant_compatible(bare, titled),
                "{bare} vs {titled}"
            );
        }

        assert!(!honorific_titles_conflict("田中", "田中部長"));
        assert!(!honorific_titles_conflict("김서연과장님", "김서연 과장님"));
        assert!(!has_role_title_mismatch("김서연과장님", "김서연 과장님"));
        assert!(!person_title_variant_compatible("Ada", "Ada"));

        // Bare Korean role-title stripping feeds multi-word colliding-colleague guards.
        assert_eq!(
            strip_bare_korean_role_title_normalized(&normalize_resolution_query(
                "Alice Smith 과장"
            )),
            Some("alice smith")
        );
        assert_eq!(
            strip_bare_korean_role_title_normalized(&normalize_resolution_query("김 민수 과장")),
            Some("김 민수")
        );
        let mut guard_bases = std::collections::HashSet::new();
        insert_person_guard_bases(&mut guard_bases, "Alice Smith 과장");
        insert_person_guard_bases(&mut guard_bases, "김 민수 과장");
        assert!(guard_bases.contains("alice smith"));
        assert!(guard_bases.contains("김 민수"));

        // Bare space-separated Korean role titles participate in defensive vetoes
        // and conflicting-title guards without opening positive Layer B stripping.
        assert!(has_role_title_mismatch("Alice Smith 과장", "Alice Smith"));
        assert!(has_role_title_mismatch("김 민수 과장", "김 민수"));
        assert!(honorific_titles_conflict("김민수 과장", "김민수 부장"));
        assert!(!honorific_titles_conflict("김민수 과장", "김민수 과장님"));
        assert!(!has_role_title_mismatch("김민수 과장", "김민수 과장님"));
        assert_eq!(strip_title_suffix_normalized("김민수 과장"), None);
        let mut bare_ko_titles = ConflictingTitleIndex::new();
        bare_ko_titles.record_form("김민수 과장");
        bare_ko_titles.record_form("김민수 부장");
        assert!(bare_ko_titles.conflicts_with_base("김민수"));

        // Non-name Japanese polite stems (digits or punctuation only) must not strip.
        for non_name in ["123さん", "--さん", "123ちゃん", "--くん", "99さま"] {
            assert_eq!(
                super::strip_polite_honorific_normalized(&normalize_resolution_query(non_name)),
                None,
                "{non_name}"
            );
        }
        assert_eq!(
            super::strip_polite_honorific_normalized(&normalize_resolution_query("Élodieさん")),
            Some("élodie")
        );

        // Space-before-`님` Korean titles, unspaced Latin+Korean `-님` titles,
        // and non-alphabetic stems.
        assert!(has_role_title_mismatch("네이버", "네이버 대표 님"));
        assert!(has_role_title_mismatch("김서연", "김서연 과장 님"));
        assert!(honorific_titles_conflict(
            "김민수 부장 님",
            "김민수 본부장 님"
        ));
        assert_eq!(
            strip_title_suffix_normalized(&normalize_resolution_query("김서연 과장 님")),
            Some(("김서연", "과장"))
        );
        assert!(has_role_title_mismatch("Google", "Google대표님"));
        assert!(has_role_title_mismatch("Alice", "Alice과장님"));
        assert!(honorific_titles_conflict("Google대표님", "Google이사님"));
        assert_eq!(
            strip_title_suffix_normalized(&normalize_resolution_query("Google대표님")),
            None
        );
        assert_eq!(
            strip_title_suffix_normalized(&normalize_resolution_query("123 과장님")),
            None
        );
        assert_eq!(
            strip_bare_korean_role_title_normalized(&normalize_resolution_query("123 과장")),
            None
        );
    }
}
