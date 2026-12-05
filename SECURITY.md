# Security policy

## Reporting a vulnerability

**Do not open a public issue** for security vulnerabilities. Use GitHub's
[*Report a vulnerability*](../../security/advisories/new) feature (the repository's Security tab).

If possible, include:

- the app and apkeep versions, and the operating system;
- steps to reproduce;
- expected impact (e.g. token leak, command execution).

We reply within 7 days. We ask that public disclosure wait for the fix or 90 days, whichever comes first.

## Scope

Of particular interest:

- leaking the AAS token or the `oauth_token` (logs, files, process arguments, messages);
- the sign-in window navigating outside Google domains;
- argument or command injection into apkeep;
- Google's page reaching the app's IPC.

## Official binaries

The only official download channel is this repository's Releases page. Every release publishes `SHA256SUMS.txt`; check the sum before installing. Be wary of copies distributed elsewhere: an app that asks for a Google sign-in is an obvious target for account theft.
