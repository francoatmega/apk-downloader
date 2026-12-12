//! Play Store search: query validation, URL building and best-effort parsing
//! of the public search results page.
//!
//! apkeep downloads by package id but cannot search, so the app fetches the
//! public `play.google.com/store/search?c=apps` page (done in the Tauri layer,
//! which has the HTTP client) and parses it here.
//!
//! The page is server-rendered HTML whose CSS class names are obfuscated and
//! change over time, so the parser leans only on stable, semantic anchors:
//!
//!   * every result is an `<a href="/store/apps/details?id=PKG">` link;
//!   * the featured result carries the app name in the anchor's `aria-label`;
//!   * grid results carry name/developer in the first two `<span>` texts that
//!     follow the anchor.
//!
//! The package id — the only thing [`crate::apkeep::download`] actually needs —
//! is always recovered and validated; title and developer are best-effort and
//! fall back to the package id. This module is the one place to adjust when
//! Google changes the markup; the test fixture is a trimmed real page.

use crate::input::is_valid_package_id;

/// Why a search query was rejected before any network call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchError {
    /// Empty (or whitespace-only) query.
    Empty,
    /// Longer than [`MAX_QUERY_LEN`] characters.
    TooLong,
}

impl SearchError {
    /// Stable code the UI uses to pick the translated message.
    pub fn code(&self) -> &'static str {
        match self {
            SearchError::Empty => "empty",
            SearchError::TooLong => "too_long",
        }
    }
}

/// Longest accepted query, in characters.
pub const MAX_QUERY_LEN: usize = 100;

/// At most this many results are returned to the UI.
pub const MAX_RESULTS: usize = 30;

/// Hard cap on the slice scanned after each anchor when looking for the title,
/// so a stray last card does not pull text from the page footer.
const CARD_WINDOW: usize = 4096;

/// A single app found in the search results.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchResult {
    /// Android package id, e.g. `com.whatsapp`. Always a valid id.
    pub package_id: String,
    /// App name; falls back to the package id when the markup hides it.
    pub title: String,
    /// Developer name, when the markup exposes it.
    pub developer: Option<String>,
}

/// Trims and length-checks a query. Returns the cleaned query.
pub fn validate_query(raw: &str) -> Result<String, SearchError> {
    let q = raw.trim();
    if q.is_empty() {
        return Err(SearchError::Empty);
    }
    if q.chars().count() > MAX_QUERY_LEN {
        return Err(SearchError::TooLong);
    }
    Ok(q.to_string())
}

/// Percent-encodes a value for use in a query string (RFC 3986 unreserved kept).
pub fn encode_query(q: &str) -> String {
    let mut out = String::with_capacity(q.len() * 3);
    for b in q.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// True for a short `hl`/`gl` token (letters, digits, `-`, `_`), safe to put in
/// the URL without further encoding.
fn is_safe_locale_token(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 10
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Builds the search URL. `hl` (language) and `gl` (country) are optional; when
/// absent Google infers them from the request. Invalid tokens are dropped.
pub fn search_url(query: &str, hl: Option<&str>, gl: Option<&str>) -> String {
    let mut url = format!("https://play.google.com/store/search?q={}&c=apps", encode_query(query));
    if let Some(hl) = hl.filter(|v| is_safe_locale_token(v)) {
        url.push_str(&format!("&hl={hl}"));
    }
    if let Some(gl) = gl.filter(|v| is_safe_locale_token(v)) {
        url.push_str(&format!("&gl={gl}"));
    }
    url
}

/// Splits a locale like `pt_BR` or `pt-BR` into `(hl, gl)` = (`pt`, `BR`).
/// A bare language (`pt`) yields `(pt, None)`.
pub fn locale_to_hl_gl(locale: &str) -> (Option<String>, Option<String>) {
    let locale = locale.trim();
    if locale.is_empty() {
        return (None, None);
    }
    let mut it = locale.splitn(2, |c| c == '_' || c == '-');
    let hl = it.next().filter(|s| !s.is_empty()).map(str::to_string);
    let gl = it.next().filter(|s| !s.is_empty()).map(str::to_string);
    (hl, gl)
}

// ---------- parsing ----------

/// Reads the value of a double-quoted attribute `name="..."` from an open tag.
fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let key = format!("{name}=\"");
    let start = tag.find(&key)? + key.len();
    let end = tag[start..].find('"')? + start;
    Some(&tag[start..end])
}

/// Extracts and validates the package id from a `details?id=...` href.
fn package_from_href(href: &str) -> Option<String> {
    let i = href.find("id=")? + 3;
    let rest = &href[i..];
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '_'))
        .unwrap_or(rest.len());
    let pkg = &rest[..end];
    is_valid_package_id(pkg).then(|| pkg.to_string())
}

/// Decodes the handful of HTML entities that show up in app names.
fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < s.len() {
        if bytes[i] == b'&' {
            if let Some(semi) = s[i..].find(';').map(|j| i + j) {
                let ent = &s[i + 1..semi];
                let replacement = match ent {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    _ if ent.starts_with("#x") || ent.starts_with("#X") => {
                        u32::from_str_radix(&ent[2..], 16).ok().and_then(char::from_u32)
                    }
                    _ if ent.starts_with('#') => ent[1..].parse::<u32>().ok().and_then(char::from_u32),
                    _ => None,
                };
                if let Some(c) = replacement {
                    out.push(c);
                    i = semi + 1;
                    continue;
                }
            }
        }
        let ch = s[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// True when a span's text is a bare rating/number ("4.7", "1,234") or a star
/// label, i.e. not an app or developer name.
fn is_noise_text(t: &str) -> bool {
    t.is_empty()
        || t.to_ascii_lowercase().contains("star")
        || t.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',')
}

/// Collects up to `n` meaningful `<span>` texts from a slice, in order.
fn span_texts(slice: &str, n: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = slice;
    while out.len() < n {
        let Some(open) = rest.find("<span") else { break };
        rest = &rest[open..];
        let Some(gt) = rest.find('>') else { break };
        let after = &rest[gt + 1..];
        let Some(close) = after.find("</span>") else { break };
        let text = decode_entities(after[..close].trim());
        if !is_noise_text(&text) {
            out.push(text);
        }
        rest = &after[close + "</span>".len()..];
    }
    out
}

/// Byte offsets of every `<a ...>` open tag, with the tag text itself.
fn anchor_tags(html: &str) -> Vec<(usize, usize, &str)> {
    let mut tags = Vec::new();
    let mut from = 0;
    while let Some(rel) = html[from..].find("<a ") {
        let start = from + rel;
        match html[start..].find('>') {
            Some(gt) => {
                let end = start + gt + 1;
                tags.push((start, end, &html[start..end]));
                from = end;
            }
            None => break,
        }
    }
    tags
}

/// Parses the search results HTML into a de-duplicated, order-preserving list.
pub fn parse_results(html: &str) -> Vec<SearchResult> {
    let anchors = anchor_tags(html);
    // App anchors only: those that link to a details page with a valid id.
    let apps: Vec<(usize, &str, String)> = anchors
        .iter()
        .filter_map(|(_, end, tag)| {
            let href = attr(tag, "href")?;
            if !href.contains("/store/apps/details?id=") {
                return None;
            }
            package_from_href(href).map(|pkg| (*end, *tag, pkg))
        })
        .collect();

    let mut results = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (i, (end, tag, pkg)) in apps.iter().enumerate() {
        if results.len() >= MAX_RESULTS {
            break;
        }
        if !seen.insert(pkg.clone()) {
            continue;
        }
        let window_end = apps.get(i + 1).map(|(e, _, _)| *e).unwrap_or(html.len()).min(end + CARD_WINDOW);
        let slice = &html[*end..window_end.max(*end)];

        let aria = attr(tag, "aria-label").map(decode_entities).filter(|s| !s.is_empty());
        let (title, developer) = match aria {
            // Featured card: the anchor's aria-label is the name; the developer
            // sits in a <div> with an obfuscated class, so it is left out.
            Some(name) => (name, None),
            // Grid card: first two meaningful spans are name and developer.
            None => {
                let mut spans = span_texts(slice, 2).into_iter();
                let title = spans.next().unwrap_or_else(|| pkg.clone());
                (title, spans.next())
            }
        };
        results.push(SearchResult {
            package_id: pkg.clone(),
            title,
            developer,
        });
    }
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_validation() {
        assert_eq!(validate_query("  whatsapp \n").unwrap(), "whatsapp");
        assert_eq!(validate_query("   ").unwrap_err(), SearchError::Empty);
        assert_eq!(validate_query("").unwrap_err(), SearchError::Empty);
        let long = "a".repeat(MAX_QUERY_LEN + 1);
        assert_eq!(validate_query(&long).unwrap_err(), SearchError::TooLong);
        assert!(validate_query(&"a".repeat(MAX_QUERY_LEN)).is_ok());
    }

    #[test]
    fn encoding_and_url() {
        assert_eq!(encode_query("hello world"), "hello%20world");
        assert_eq!(encode_query("a&b=c"), "a%26b%3Dc");
        assert_eq!(encode_query("café"), "caf%C3%A9");
        assert_eq!(encode_query("keep-._~"), "keep-._~");
        assert_eq!(
            search_url("whats app", Some("pt"), Some("BR")),
            "https://play.google.com/store/search?q=whats%20app&c=apps&hl=pt&gl=BR"
        );
        assert_eq!(
            search_url("x", None, None),
            "https://play.google.com/store/search?q=x&c=apps"
        );
        // Unsafe locale tokens are dropped.
        assert_eq!(
            search_url("x", Some("pt&evil"), None),
            "https://play.google.com/store/search?q=x&c=apps"
        );
    }

    #[test]
    fn locale_split() {
        assert_eq!(locale_to_hl_gl("pt_BR"), (Some("pt".into()), Some("BR".into())));
        assert_eq!(locale_to_hl_gl("en-US"), (Some("en".into()), Some("US".into())));
        assert_eq!(locale_to_hl_gl("pt"), (Some("pt".into()), None));
        assert_eq!(locale_to_hl_gl("  "), (None, None));
    }

    #[test]
    fn entities() {
        assert_eq!(decode_entities("Calls &amp; Messages"), "Calls & Messages");
        assert_eq!(decode_entities("it&#39;s"), "it's");
        assert_eq!(decode_entities("a&#x26;b"), "a&b");
        assert_eq!(decode_entities("plain"), "plain");
    }

    #[test]
    fn package_extraction() {
        assert_eq!(package_from_href("/store/apps/details?id=com.whatsapp").as_deref(), Some("com.whatsapp"));
        assert_eq!(
            package_from_href("/store/apps/details?id=com.whatsapp&hl=en").as_deref(),
            Some("com.whatsapp")
        );
        assert_eq!(package_from_href("/store/apps/details?id=com").as_deref(), None);
        assert_eq!(package_from_href("/store/apps/details?id=").as_deref(), None);
    }

    #[test]
    fn parses_fixture() {
        let html = include_str!("../tests/fixtures/search_results.html");
        let r = parse_results(html);
        assert_eq!(r.len(), 3, "expected three results, got {r:?}");

        // Featured card: title from the anchor's aria-label.
        assert_eq!(r[0].package_id, "com.whatsapp");
        assert_eq!(r[0].title, "WhatsApp");

        // Grid cards: title + developer from spans.
        assert_eq!(r[1].package_id, "com.facebook.orca");
        assert_eq!(r[1].title, "Messenger");
        assert_eq!(r[1].developer.as_deref(), Some("Meta Platforms, Inc."));

        assert_eq!(r[2].package_id, "org.telegram.messenger");
        assert_eq!(r[2].title, "Telegram");
        assert_eq!(r[2].developer.as_deref(), Some("Telegram FZ-LLC"));
    }

    #[test]
    fn dedupes_and_falls_back_to_package_id() {
        let html = r#"
            <a href="/store/apps/details?id=com.a.b"></a><div><span>Alpha</span><span>Dev A</span></div>
            <a href="/store/apps/details?id=com.a.b"></a>
            <a href="/store/apps/details?id=com.c.d"></a><div>no spans here</div>
        "#;
        let r = parse_results(html);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].package_id, "com.a.b");
        assert_eq!(r[0].title, "Alpha");
        assert_eq!(r[1].package_id, "com.c.d");
        assert_eq!(r[1].title, "com.c.d", "missing title falls back to the package id");
        assert_eq!(r[1].developer, None);
    }

    #[test]
    fn ignores_non_app_anchors_and_ratings() {
        let html = r#"
            <a href="https://support.google.com/">Help</a>
            <a href="/store/apps/details?id=com.x.y"></a><div>
              <span>4.7</span><span>Rated 4.7 stars</span><span>Real Name</span><span>Real Dev</span>
            </div>
        "#;
        let r = parse_results(html);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].title, "Real Name");
        assert_eq!(r[0].developer.as_deref(), Some("Real Dev"));
    }
}
