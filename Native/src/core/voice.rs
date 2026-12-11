//! Spoken quick add. Speech recognisers write "9 a.m.", "priority one" and
//! "hashtag work"; quick add reads "9am", "p1" and "#work".

use regex::Regex;
use std::sync::LazyLock;

fn re(p: &str) -> Regex {
    Regex::new(p).expect("pattern")
}

static AMPM: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\b([ap])\.\s?m\.?"));
static PRIORITY: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\b(?:priority|prio)\s+(one|two|three|four|1|2|3|4)\b"));
static URGENT: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\b(?:high priority|urgent)\b"));
static PROJECT: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\b(?:hashtag|hash|in project|project)\s+([\p{L}\p{N}_\-]+)"));
static TAG: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\b(?:at sign|tag|label)\s+([\p{L}\p{N}_\-]+)"));
static OCLOCK: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\b(\d{1,2})\s*o'?\s?clock\b"));

/// Turn dictated text into quick-add text: "Call Anna tomorrow at 9 a.m.
/// priority one." → "Call Anna tomorrow at 9am p1".
pub fn normalise_spoken(text: &str) -> String {
    let mut s = text.trim().trim_end_matches(['.', '!', '?']).to_string();
    s = AMPM.replace_all(&s, "${1}m").into_owned();
    // "9 am" → "9am", "9:30 pm" → "9:30pm"
    s = re(r"(?i)\b(\d{1,2}(?::\d{2})?)\s+([ap]m)\b")
        .replace_all(&s, "$1$2")
        .to_lowercase_ampm();
    s = OCLOCK.replace_all(&s, "$1:00").into_owned();
    s = PRIORITY
        .replace_all(&s, |c: &regex::Captures| {
            let n = match c[1].to_lowercase().as_str() {
                "one" | "1" => 1,
                "two" | "2" => 2,
                "three" | "3" => 3,
                _ => 4,
            };
            format!("p{n}")
        })
        .into_owned();
    s = URGENT.replace_all(&s, "p1").into_owned();
    s = PROJECT.replace_all(&s, "#$1").into_owned();
    s = TAG.replace_all(&s, "@$1").into_owned();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => s,
    }
}

trait AmPm {
    fn to_lowercase_ampm(self) -> String;
}

impl AmPm for std::borrow::Cow<'_, str> {
    fn to_lowercase_ampm(self) -> String {
        re(r"(\d)(AM|PM|Am|Pm)\b")
            .replace_all(&self, |c: &regex::Captures| {
                format!("{}{}", &c[1], c[2].to_lowercase())
            })
            .into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::normalise_spoken;

    #[test]
    fn spoken_text_becomes_quick_add_text() {
        assert_eq!(
            normalise_spoken("call Anna tomorrow at 9 a.m. priority one."),
            "Call Anna tomorrow at 9am p1"
        );
        assert_eq!(
            normalise_spoken("Gym at 6 PM hashtag health"),
            "Gym at 6pm #health"
        );
        assert_eq!(
            normalise_spoken("pay rent at 5 o'clock tag home"),
            "Pay rent at 5:00 @home"
        );
    }
}
