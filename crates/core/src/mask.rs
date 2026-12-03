//! Mascaramento de tokens: nada que se pareça com um token sai para log, tela ou área de transferência.

/// Prefixos de tokens do Google que precisam ser escondidos.
const TOKEN_PREFIXES: &[&str] = &["aas_et/", "oauth2_4/", "oauth2_1/", "ya29.", "1//"];

const MASK: &str = "***";

fn is_token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '~' | '+' | '/' | '=' | '%')
}

/// Substitui o corpo de qualquer token conhecido por `***`, mantendo o prefixo
/// (útil para diagnóstico sem revelar o segredo).
pub fn mask_secrets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let bytes = text.as_bytes();
    'outer: while i < bytes.len() {
        for p in TOKEN_PREFIXES {
            if text[i..].starts_with(p) {
                // "1//" só é token se vier de um refresh token longo; exige corpo com 20+ chars
                let body_start = i + p.len();
                let body_len = text[body_start..]
                    .char_indices()
                    .find(|(_, c)| !is_token_char(*c))
                    .map(|(j, _)| j)
                    .unwrap_or(text.len() - body_start);
                let min = if *p == "1//" { 20 } else { 1 };
                if body_len >= min {
                    out.push_str(p);
                    out.push_str(MASK);
                    i = body_start + body_len;
                    continue 'outer;
                }
            }
        }
        let ch = text[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// Mascara também valores literais conhecidos (o token real em uso), caso apareçam
/// sem prefixo reconhecível.
pub fn mask_with(text: &str, secrets: &[&str]) -> String {
    let mut s = mask_secrets(text);
    for secret in secrets.iter().filter(|s| s.len() >= 8) {
        s = s.replace(secret, MASK);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_aas_and_oauth() {
        let t = "AAS Token: aas_et/AKppINa-x_9yZ==\nusing oauth2_4/0AeanS0b-abc.def end";
        let m = mask_secrets(t);
        assert_eq!(m, "AAS Token: aas_et/***\nusing oauth2_4/*** end");
        assert!(!m.contains("AKpp"));
        assert!(!m.contains("0AeanS0b"));
    }

    #[test]
    fn keeps_normal_text() {
        let t = "Error: app not found (com.example.app) — açaí 1//x";
        assert_eq!(mask_secrets(t), t);
    }

    #[test]
    fn masks_literal_secret() {
        let m = mask_with("token=SECRETVALUE123 end", &["SECRETVALUE123"]);
        assert_eq!(m, "token=*** end");
    }

    #[test]
    fn masks_access_token() {
        assert_eq!(mask_secrets("Bearer ya29.a0AfH6SM"), "Bearer ya29.***");
    }
}
