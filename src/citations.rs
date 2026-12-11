//! Optional source labels and function-word exclusions.

const COMMON: &[&str] = &[
    "about",
    "after",
    "again",
    "according",
    "although",
    "because",
    "before",
    "being",
    "below",
    "between",
    "could",
    "during",
    "every",
    "first",
    "found",
    "their",
    "there",
    "these",
    "those",
    "three",
    "through",
    "today",
    "under",
    "until",
    "which",
    "while",
    "would",
    "should",
    "where",
    "other",
    "source",
    "sources",
    "result",
    "results",
    "search",
    "based",
    "information",
    "latest",
    "current",
    "currently",
    "recent",
    "however",
    "answer",
    "question",
    "around",
    "approximately",
    "since",
    "still",
    "ancak",
    "göre",
    "kadar",
    "olarak",
    "şimdi",
    "bugün",
    "sonra",
    "önce",
    "itibaren",
];
pub fn is_common_term(word: &str) -> bool {
    COMMON.contains(&word)
}

pub fn source_label(answer: &str) -> &'static str {
    if answer.chars().any(|ch| "ğışĞİŞ".contains(ch)) {
        "Kaynaklar"
    } else {
        "Sources"
    }
}
