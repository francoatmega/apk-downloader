//! Classificação das falhas do apkeep em situações conhecidas (seção "Tratamento de erros").
//!
//! Os trechos de texto abaixo são o ponto de partida e PRECISAM ser conferidos contra
//! saídas reais de cada versão suportada do apkeep. Ao capturar uma saída nova, grave-a em
//! `crates/core/tests/fixtures/` e acrescente o caso em `tests/integration.rs`.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    /// `oauth_token` expirado ou já usado, na troca pelo token AAS.
    OauthExpired,
    /// Token AAS inválido ou revogado, no download (RF-13).
    AuthInvalid,
    /// O package id não existe ou foi removido da loja.
    AppNotFound,
    /// App indisponível para o perfil de dispositivo ou região.
    Unavailable,
    /// App pago.
    Paid,
    /// Falha de conexão ou tempo limite.
    Network,
    /// Pasta sem permissão ou disco cheio.
    Write,
    /// Limite de requisições do Google.
    RateLimited,
    /// O usuário cancelou.
    Cancelled,
    /// apkeep não pôde ser executado.
    Spawn,
    /// Qualquer outra saída com erro.
    Unknown,
}

impl ErrorKind {
    pub fn code(&self) -> &'static str {
        match self {
            ErrorKind::OauthExpired => "oauth_expired",
            ErrorKind::AuthInvalid => "auth_invalid",
            ErrorKind::AppNotFound => "app_not_found",
            ErrorKind::Unavailable => "unavailable",
            ErrorKind::Paid => "paid",
            ErrorKind::Network => "network",
            ErrorKind::Write => "write",
            ErrorKind::RateLimited => "rate_limited",
            ErrorKind::Cancelled => "cancelled",
            ErrorKind::Spawn => "spawn",
            ErrorKind::Unknown => "unknown",
        }
    }
}

/// Erro devolvido à interface: categoria + detalhe técnico já mascarado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApkeepError {
    pub kind: ErrorKind,
    pub detail: String,
}

impl ApkeepError {
    pub fn new(kind: ErrorKind, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: crate::mask::mask_secrets(&detail.into()),
        }
    }
}

impl fmt::Display for ApkeepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.kind.code(), self.detail)
    }
}

impl std::error::Error for ApkeepError {}

/// Em que etapa a saída foi produzida: os mesmos textos significam coisas diferentes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Exchange,
    Download,
}

// Ordem importa: o primeiro grupo que casar vence.
const RATE_LIMIT: &[&str] = &["429", "too many requests", "rate limit", "ratelimit", "quota exceeded"];
const PAID: &[&str] = &["purchase", "paid app", "not free", "requires payment", "buy the app"];
const UNAVAILABLE: &[&str] = &[
    "not available",
    "unavailable",
    "incompatible",
    "not compatible",
    "isn't available",
    "is not supported on this device",
    "device is not supported",
    "not offered in your country",
    "country",
];
const NOT_FOUND: &[&str] = &[
    "not found",
    "item not found",
    "404",
    "does not exist",
    "no such app",
    "invalid app id",
];
const AUTH: &[&str] = &[
    "badauthentication",
    "bad authentication",
    "authentication",
    "unauthorized",
    "401",
    "403",
    "invalid token",
    "token is invalid",
    "aas token",
    "login",
    "log in",
    "credentials",
    "needsbrowser",
    "invalid_grant",
];
const WRITE: &[&str] = &[
    "permission denied",
    "os error 13",
    "os error 5)",
    "access is denied",
    "no space left",
    "os error 28",
    "os error 112",
    "read-only file system",
    "os error 30",
    "could not create",
    "failed to create",
];
const NETWORK: &[&str] = &[
    "connection",
    "timed out",
    "timeout",
    "dns",
    "network",
    "error sending request",
    "failed to lookup address",
    "tls",
    "certificate",
    "os error 10060",
    "os error 110",
];

fn any(hay: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| hay.contains(n))
}

/// Classifica a saída (stdout + stderr) de uma execução que falhou.
pub fn classify(output: &str, stage: Stage) -> ErrorKind {
    let s = output.to_ascii_lowercase();

    if stage == Stage::Exchange {
        // Na troca, qualquer recusa de credencial significa que o oauth_token não vale mais.
        if any(&s, RATE_LIMIT) {
            return ErrorKind::RateLimited;
        }
        if any(&s, NETWORK) && !any(&s, AUTH) {
            return ErrorKind::Network;
        }
        if any(&s, AUTH) || s.contains("oauth") || s.contains("expired") || s.contains("invalid") {
            return ErrorKind::OauthExpired;
        }
        return ErrorKind::Unknown;
    }

    if any(&s, RATE_LIMIT) {
        ErrorKind::RateLimited
    } else if any(&s, PAID) {
        ErrorKind::Paid
    } else if any(&s, WRITE) {
        ErrorKind::Write
    } else if any(&s, AUTH) {
        ErrorKind::AuthInvalid
    } else if any(&s, NOT_FOUND) {
        ErrorKind::AppNotFound
    } else if any(&s, UNAVAILABLE) {
        ErrorKind::Unavailable
    } else if any(&s, NETWORK) {
        ErrorKind::Network
    } else {
        ErrorKind::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ErrorKind::*;

    #[test]
    fn download_cases() {
        let cases = [
            ("Error: BadAuthentication", AuthInvalid),
            (
                "Could not log in to Google Play. Please check your credentials",
                AuthInvalid,
            ),
            ("Error: Item not found.", AppNotFound),
            ("com.x could not be downloaded: app not found", AppNotFound),
            ("Your device is not compatible with this version", Unavailable),
            ("This item isn't available in your country", Unavailable),
            ("Error: purchase required", Paid),
            ("HTTP status 429 Too Many Requests", RateLimited),
            (
                "error sending request for url (https://android.clients.google.com/...)",
                Network,
            ),
            ("Permission denied (os error 13)", Write),
            ("No space left on device (os error 28)", Write),
            ("something odd", Unknown),
        ];
        for (txt, want) in cases {
            assert_eq!(classify(txt, Stage::Download), want, "{txt}");
        }
    }

    #[test]
    fn exchange_cases() {
        assert_eq!(classify("Error: BadAuthentication", Stage::Exchange), OauthExpired);
        assert_eq!(classify("oauth token expired", Stage::Exchange), OauthExpired);
        assert_eq!(
            classify("error sending request: connection refused", Stage::Exchange),
            Network
        );
        assert_eq!(classify("???", Stage::Exchange), Unknown);
    }

    #[test]
    fn detail_is_masked() {
        let e = ApkeepError::new(Unknown, "failed with aas_et/SECRET==");
        assert_eq!(e.detail, "failed with aas_et/***");
    }
}
