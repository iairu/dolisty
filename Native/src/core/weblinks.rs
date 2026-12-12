//! Web addresses in text: `https://…`, `www.…`, bare ones such as
//! `ollama.com/download`, and Markdown links `[label](https://…)`.
//! Settings texts and task notes use them to make addresses clickable.

use std::ops::Range;

/// An address found in a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebLink {
    /// The bytes of the text the link covers (for a Markdown link, the whole
    /// `[label](address)`).
    pub range: Range<usize>,
    /// The bytes that are shown: the address itself, or a Markdown link's label.
    pub shown: Range<usize>,
    /// What to open, with a scheme.
    pub url: String,
}

/// Endings that make a bare `name.ending` an address. File types that look
/// like endings (`.rs`, `.md`, `.sh`, `.so`, `.pl`, …) are left out, so
/// `main.rs` in notes stays text.
const ENDINGS: &[&str] = &[
    "com", "org", "net", "app", "io", "dev", "ai", "co", "me", "info", "edu", "gov", "eu", "uk",
    "de", "sk", "cz", "fr", "nl", "at", "ch", "ca", "us", "tv", "fm", "gg", "xyz", "page", "site",
    "cloud", "tech", "blog", "news",
];

/// Every address in `text`, in order. With `markdown`, `[label](address)`
/// is one link showing its label.
pub fn find(text: &str, markdown: bool) -> Vec<WebLink> {
    let mut out = Vec::new();
    let mut from = 0;
    if markdown {
        let mut at = 0;
        while let Some(open) = text[at..].find('[').map(|i| i + at) {
            let Some(close) = text[open..].find("](").map(|i| i + open) else {
                break;
            };
            let label = &text[open + 1..close];
            let rest = &text[close + 2..];
            let end = rest.find(')');
            match end {
                Some(end)
                    if !label.is_empty()
                        && !label.contains(['[', '\n'])
                        && !rest[..end].contains(char::is_whitespace)
                        && has_scheme(&rest[..end]) =>
                {
                    plain(text, from, open, &mut out);
                    let finish = close + 2 + end + 1;
                    out.push(WebLink {
                        range: open..finish,
                        shown: open + 1..close,
                        url: rest[..end].to_string(),
                    });
                    from = finish;
                    at = finish;
                }
                _ => at = open + 1,
            }
        }
    }
    plain(text, from, text.len(), &mut out);
    out
}

fn has_scheme(s: &str) -> bool {
    let l = s.to_ascii_lowercase();
    (l.starts_with("https://") || l.starts_with("http://")) && s.len() > 8
        || l.starts_with("mailto:") && s.len() > 7
}

/// Plain addresses in `text[from..to]`.
fn plain(text: &str, from: usize, to: usize, out: &mut Vec<WebLink>) {
    let part = &text[from..to];
    let mut start = None;
    for (i, c) in part
        .char_indices()
        .chain(std::iter::once((part.len(), ' ')))
    {
        if c.is_whitespace() {
            if let Some(s) = start.take() {
                if let Some(link) = word(part, s, i) {
                    out.push(WebLink {
                        range: from + link.range.start..from + link.range.end,
                        shown: from + link.range.start..from + link.range.end,
                        url: link.url,
                    });
                }
            }
        } else if start.is_none() {
            start = Some(i);
        }
    }
}

/// The address in one whitespace-free word, without the punctuation around it.
fn word(text: &str, mut s: usize, mut e: usize) -> Option<WebLink> {
    let lead = |c: char| {
        matches!(
            c,
            '(' | '[' | '"' | '\'' | '«' | '“' | '‘' | '„' | '‚' | '<'
        )
    };
    while let Some(c) = text[s..e].chars().next().filter(|c| lead(*c)) {
        s += c.len_utf8();
    }
    // `label](https://…` and the like: the address starts at its scheme.
    let lower = text[s..e].to_ascii_lowercase();
    if let Some(i) = lower.find("http://").or_else(|| lower.find("https://")) {
        if i > 0 && !lower[..i].ends_with(|c: char| c.is_alphanumeric()) {
            s += i;
        }
    }
    loop {
        let w = &text[s..e];
        let c = w.chars().last()?;
        let strip = match c {
            '.' | ',' | ';' | ':' | '!' | '?' | '"' | '\'' | '»' | '”' | '’' | '“' | '‘' | ']'
            | '>' => true,
            ')' => w.matches('(').count() < w.matches(')').count(),
            _ => false,
        };
        if !strip {
            break;
        }
        e -= c.len_utf8();
    }
    let w = &text[s..e];
    // Placeholders such as `https://…/<id>` are not addresses to open.
    if w.contains(['<', '>', '…', '`', '*', '{', '}']) {
        return None;
    }
    let lower = w.to_ascii_lowercase();
    let (url, rest) = if lower.starts_with("https://") || lower.starts_with("http://") {
        let after = &w[w.find("://")? + 3..];
        (w.to_string(), after)
    } else if lower.starts_with("www.") {
        (format!("https://{w}"), w)
    } else {
        if w.contains('@') {
            return None;
        }
        (format!("https://{w}"), w)
    };
    let host_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let host = rest[..host_end].rsplit('@').next()?;
    let host = host.split(':').next()?.to_ascii_lowercase();
    if host.is_empty() || host.contains("example.") || host.ends_with(".local") {
        return None;
    }
    let bare = !(lower.starts_with("https://") || lower.starts_with("http://"));
    if bare {
        let labels: Vec<&str> = host.split('.').collect();
        let ok = labels.len() >= 2
            && labels
                .iter()
                .all(|l| !l.is_empty() && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
            && ENDINGS.contains(labels.last()?);
        if !ok {
            return None;
        }
        // A colon after the name that is not a port (`note.com:` in text).
        if rest[..host_end].contains(':')
            && !rest[..host_end]
                .rsplit(':')
                .next()
                .is_some_and(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
        {
            return None;
        }
    } else if !host.chars().any(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    Some(WebLink {
        range: s..e,
        shown: s..e,
        url,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn urls(text: &str, markdown: bool) -> Vec<(String, String)> {
        find(text, markdown)
            .into_iter()
            .map(|l| (text[l.shown].to_string(), l.url))
            .collect()
    }

    fn pair(shown: &str, url: &str) -> (String, String) {
        (shown.to_string(), url.to_string())
    }

    #[test]
    fn finds_addresses_with_and_without_a_scheme() {
        assert_eq!(
            urls("Install it from ollama.com and start it.", false),
            vec![pair("ollama.com", "https://ollama.com")]
        );
        assert_eq!(
            urls(
                "make one at myaccount.google.com/apppasswords. Then (see https://x.org/a_(b)), www.rust-lang.org!",
                false
            ),
            vec![
                pair("myaccount.google.com/apppasswords", "https://myaccount.google.com/apppasswords"),
                pair("https://x.org/a_(b)", "https://x.org/a_(b)"),
                pair("www.rust-lang.org", "https://www.rust-lang.org"),
            ]
        );
        assert_eq!(
            urls("Ticket: http://localhost:8080/t/1, done", false),
            vec![pair(
                "http://localhost:8080/t/1",
                "http://localhost:8080/t/1"
            )]
        );
    }

    #[test]
    fn leaves_placeholders_files_and_emails_alone() {
        for text in [
            "Your server's address, such as https://cloud.example.com/remote.php/dav, and",
            "paste https://maker.ifttt.com/trigger/<event>/with/key/<your key>.",
            "paste http://homeassistant.local:8123/api/webhook/<id>.",
            "Edit main.rs and README.md, then mail me@gmail.com",
            "e.g. this, 2.5 hours, v0.6.1 and node.js",
            "https:// alone",
        ] {
            assert_eq!(urls(text, false), vec![], "{text}");
        }
    }

    #[test]
    fn markdown_links_show_their_label() {
        let text = "See [the docs](https://dolisty.app/docs) or dolisty.app, not [x](y).";
        assert_eq!(
            urls(text, true),
            vec![
                pair("the docs", "https://dolisty.app/docs"),
                pair("dolisty.app", "https://dolisty.app"),
            ]
        );
        let links = find(text, true);
        assert_eq!(
            &text[links[0].range.clone()],
            "[the docs](https://dolisty.app/docs)"
        );
        // Without Markdown the address inside is still found.
        assert_eq!(
            urls("[the docs](https://dolisty.app/docs)", false),
            vec![pair("https://dolisty.app/docs", "https://dolisty.app/docs")]
        );
    }

    #[test]
    fn works_on_text_that_is_not_ascii() {
        assert_eq!(
            urls(
                "Nainštalujte ho z ollama.com a spustite ho (Windows, macOS a Linux).",
                false
            ),
            vec![pair("ollama.com", "https://ollama.com")]
        );
        assert_eq!(
            urls("„https://dolisty.app“ ×", false),
            vec![pair("https://dolisty.app", "https://dolisty.app")]
        );
    }
}
