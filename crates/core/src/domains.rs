//! Domains the sign-in window may navigate to.

/// Allowed host suffixes (the host must equal the suffix or end in `.suffix`).
const ALLOWED_SUFFIXES: &[&str] = &[
    "google.com",
    "gstatic.com",
    "googleapis.com",
    "googleusercontent.com",
    "google-analytics.com",
    "googletagmanager.com",
    "recaptcha.net",
    // Google redirects through accounts.youtube.com to propagate the session
    "accounts.youtube.com",
];

/// Regional domains (`google.com.br`, `google.de`, `google.co.uk`...).
fn is_regional_google(host: &str) -> bool {
    let labels: Vec<&str> = host.split('.').collect();
    // look for a "google" label followed only by a TLD/ccTLD (1 or 2 short labels)
    if let Some(pos) = labels.iter().position(|l| *l == "google") {
        let tail = &labels[pos + 1..];
        return match tail {
            [tld] => tld.len() == 2,
            [sld, cc] => matches!(*sld, "com" | "co") && cc.len() == 2,
            _ => false,
        };
    }
    false
}

/// `true` if the URL (scheme + host) may be opened in the sign-in window.
pub fn is_allowed_login_url(url: &str) -> bool {
    if url == "about:blank" {
        return true;
    }
    let lower = url.to_ascii_lowercase();
    let rest = match lower.strip_prefix("https://") {
        Some(r) => r,
        None => return false,
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.contains('@') {
        return false;
    }
    let host = authority.split(':').next().unwrap_or("");
    is_allowed_host(host)
}

pub fn is_allowed_host(host: &str) -> bool {
    let host = host.trim_end_matches('.');
    if host.is_empty() {
        return false;
    }
    ALLOWED_SUFFIXES
        .iter()
        .any(|s| host == *s || host.ends_with(&format!(".{s}")))
        || is_regional_google(host)
}

/// Pages where Google refuses sign-in in an embedded browser
/// ("This browser or app may not be secure"). Confirm in the prototype.
pub fn is_blocked_page(url: &str) -> bool {
    let u = url.to_ascii_lowercase();
    u.starts_with("https://accounts.google.com/")
        && (u.contains("/signin/rejected") || u.contains("disallowed_useragent") || u.contains("/deniedsigninrejected"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocked_pages() {
        assert!(is_blocked_page("https://accounts.google.com/v3/signin/rejected?x=1"));
        assert!(is_blocked_page("https://accounts.google.com/signin/rejected"));
        assert!(!is_blocked_page("https://accounts.google.com/EmbeddedSetup"));
        assert!(!is_blocked_page("https://evil.com/signin/rejected"));
    }

    #[test]
    fn allows_google() {
        for u in [
            "https://accounts.google.com/EmbeddedSetup",
            "https://accounts.google.com/v3/signin/identifier?x=1",
            "https://ssl.gstatic.com/x.js",
            "https://accounts.youtube.com/accounts/SetSID",
            "https://www.google.com.br/",
            "https://accounts.google.co.uk/",
            "https://www.google.de/",
            "about:blank",
        ] {
            assert!(is_allowed_login_url(u), "{u}");
        }
    }

    #[test]
    fn blocks_others() {
        for u in [
            "http://accounts.google.com/",
            "https://evil.com/",
            "https://google.com.evil.com/",
            "https://accounts.google.com@evil.com/",
            "https://notgoogle.com/",
            "https://www.youtube.com/watch",
            "file:///etc/passwd",
            "javascript:alert(1)",
        ] {
            assert!(!is_allowed_login_url(u), "{u}");
        }
    }
}
