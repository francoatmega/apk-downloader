//! User input: Play Store URL or package id (RF-01, RF-02).
//!
//! All validation happens here, before any network call or process.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputError {
    /// Empty field.
    Empty,
    /// Looks like a URL, but not from `play.google.com/store/apps/details`.
    NotPlayStoreUrl,
    /// Play Store URL without the `id` parameter.
    MissingId,
    /// The package id does not follow the `segment.segment[...]` format.
    InvalidPackageId,
}

impl InputError {
    /// Stable code the UI uses to pick the translated message.
    pub fn code(&self) -> &'static str {
        match self {
            InputError::Empty => "empty",
            InputError::NotPlayStoreUrl => "not_play_url",
            InputError::MissingId => "missing_id",
            InputError::InvalidPackageId => "invalid_package_id",
        }
    }
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for InputError {}

/// Maximum accepted length for a package id (Android caps it at 255).
const MAX_PACKAGE_LEN: usize = 255;

/// Segments of letters, digits and `_`, separated by dots, with at least two segments.
pub fn is_valid_package_id(s: &str) -> bool {
    if s.is_empty() || s.len() > MAX_PACKAGE_LEN {
        return false;
    }
    let mut segments = 0;
    for seg in s.split('.') {
        if seg.is_empty() || !seg.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return false;
        }
        segments += 1;
    }
    segments >= 2
}

/// Accepts a `play.google.com/store/apps/details?id=...` URL (with or without a scheme)
/// or a bare package id, and returns the package id.
pub fn parse_input(raw: &str) -> Result<String, InputError> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(InputError::Empty);
    }

    if looks_like_url(s) {
        return parse_play_url(s);
    }

    if is_valid_package_id(s) {
        Ok(s.to_string())
    } else {
        Err(InputError::InvalidPackageId)
    }
}

fn looks_like_url(s: &str) -> bool {
    s.contains("://") || s.contains('/') || s.contains('?')
}

fn parse_play_url(s: &str) -> Result<String, InputError> {
    let lower = s.to_ascii_lowercase();
    let rest = if let Some(r) = strip_prefix_ci(s, &lower, "https://") {
        r
    } else if let Some(r) = strip_prefix_ci(s, &lower, "http://") {
        r
    } else if s.contains("://") {
        return Err(InputError::NotPlayStoreUrl);
    } else {
        s
    };

    // host = up to the first '/', '?' or '#'
    let host_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let host = rest[..host_end].to_ascii_lowercase();
    let host = host.strip_suffix(":443").unwrap_or(&host);
    if host != "play.google.com" {
        return Err(InputError::NotPlayStoreUrl);
    }

    let after_host = &rest[host_end..];
    // drop the fragment
    let after_host = after_host.split('#').next().unwrap_or("");
    let (path, query) = match after_host.find('?') {
        Some(i) => (&after_host[..i], &after_host[i + 1..]),
        None => (after_host, ""),
    };

    let path = path.trim_end_matches('/');
    if !path.eq_ignore_ascii_case("/store/apps/details") {
        return Err(InputError::NotPlayStoreUrl);
    }

    let id = query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(k, _)| *k == "id")
        .map(|(_, v)| v.trim())
        .filter(|v| !v.is_empty())
        .ok_or(InputError::MissingId)?;

    if is_valid_package_id(id) {
        Ok(id.to_string())
    } else {
        Err(InputError::InvalidPackageId)
    }
}

fn strip_prefix_ci<'a>(original: &'a str, lower: &str, prefix: &str) -> Option<&'a str> {
    if lower.starts_with(prefix) {
        Some(&original[prefix.len()..])
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_plain_package_id() {
        assert_eq!(
            parse_input("co.allos.customer.cariri").unwrap(),
            "co.allos.customer.cariri"
        );
        assert_eq!(parse_input("  com.whatsapp \n").unwrap(), "com.whatsapp");
        assert_eq!(parse_input("com.my_app.v2").unwrap(), "com.my_app.v2");
    }

    #[test]
    fn accepts_play_urls() {
        let cases = [
            "https://play.google.com/store/apps/details?id=co.allos.customer.cariri",
            "https://play.google.com/store/apps/details?id=co.allos.customer.cariri&hl=pt_BR&gl=BR",
            "https://play.google.com/store/apps/details?hl=pt_BR&id=co.allos.customer.cariri",
            "http://play.google.com/store/apps/details?id=co.allos.customer.cariri",
            "play.google.com/store/apps/details?id=co.allos.customer.cariri",
            "HTTPS://PLAY.GOOGLE.COM/store/apps/details?id=co.allos.customer.cariri",
            "https://play.google.com/store/apps/details/?id=co.allos.customer.cariri#reviews",
            "https://play.google.com:443/store/apps/details?id=co.allos.customer.cariri",
        ];
        for c in cases {
            assert_eq!(parse_input(c).unwrap(), "co.allos.customer.cariri", "{c}");
        }
    }

    #[test]
    fn rejects_other_urls() {
        assert_eq!(
            parse_input("https://evil.com/store/apps/details?id=com.a").unwrap_err(),
            InputError::NotPlayStoreUrl
        );
        assert_eq!(
            parse_input("https://play.google.com.evil.com/store/apps/details?id=com.a").unwrap_err(),
            InputError::NotPlayStoreUrl
        );
        assert_eq!(
            parse_input("https://play.google.com/store/movies/details?id=com.a").unwrap_err(),
            InputError::NotPlayStoreUrl
        );
        assert_eq!(
            parse_input("ftp://play.google.com/store/apps/details?id=com.a").unwrap_err(),
            InputError::NotPlayStoreUrl
        );
        assert_eq!(
            parse_input("market://details?id=com.a").unwrap_err(),
            InputError::NotPlayStoreUrl
        );
    }

    #[test]
    fn rejects_missing_or_bad_id() {
        assert_eq!(
            parse_input("https://play.google.com/store/apps/details").unwrap_err(),
            InputError::MissingId
        );
        assert_eq!(
            parse_input("https://play.google.com/store/apps/details?id=").unwrap_err(),
            InputError::MissingId
        );
        assert_eq!(
            parse_input("https://play.google.com/store/apps/details?id=com").unwrap_err(),
            InputError::InvalidPackageId
        );
        assert_eq!(
            parse_input("https://play.google.com/store/apps/details?id=com.a;rm -rf").unwrap_err(),
            InputError::InvalidPackageId
        );
    }

    #[test]
    fn rejects_invalid_package_ids() {
        for bad in [
            "", "   ", "com", "com.", ".com", "com..a", "com.a-b", "-a.b", "com.a b", "com.á", "com.a;ls", "--help",
        ] {
            assert!(parse_input(bad).is_err(), "{bad:?}");
        }
        assert_eq!(parse_input("").unwrap_err(), InputError::Empty);
        let long = format!("a.{}", "b".repeat(300));
        assert!(parse_input(&long).is_err());
    }
}
