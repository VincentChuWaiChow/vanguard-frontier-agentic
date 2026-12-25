use std::ffi::OsString;

use super::sanitize::is_marked;

/// Check if an environment variable name indicates it contains a secret value.
/// Case-insensitive match for exact names and substring patterns.
/// For `_KEY`, only matches when the name ends with `_KEY` or contains `_KEY_`
/// to avoid false positives on names like `KEYBOARD_LAYOUT` or `KEYRING_CONTROL`.
pub fn is_secret_env_var(name: &str) -> bool {
    let upper = name.to_uppercase();

    // Exact matches
    if upper == "AWS_SECRET_ACCESS_KEY"
        || upper == "GITHUB_TOKEN"
        || upper == "NPM_TOKEN"
        || upper == "SECRET"
        || upper == "TOKEN"
        || upper == "PASSWORD"
        || upper == "CREDENTIAL"
        || upper == "KEY"
        || upper == "SSH_AUTH_SOCK"
        || upper == "SSH_AGENT_PID"
        || upper == "GIT_ASKPASS"
        || upper == "GIT_ASKPASS_REQUIRE"
        || upper == "GIT_SSH"
        || upper == "GIT_SSH_COMMAND"
        || upper == "KUBECONFIG"
        || upper == "AWS_PROFILE"
        || upper == "AWS_CONFIG_FILE"
        || upper == "AWS_SHARED_CREDENTIALS_FILE"
        || upper == "GOOGLE_APPLICATION_CREDENTIALS"
        || upper == "AZURE_CONFIG_DIR"
        || upper == "NODE_OPTIONS"
    {
        return true;
    }

    // Substring matches (these are unambiguous)
    if upper.contains("_SECRET")
        || upper.contains("_TOKEN")
        || upper.contains("_PASSWORD")
        || upper.contains("_CREDENTIAL")
        || upper.starts_with("NPM_CONFIG_")
    {
        return true;
    }

    // _KEY: only match as suffix or when followed by _ (e.g., _KEY_ID)
    // This catches API_KEY, SECRET_KEY, ACCESS_KEY_ID but not KEYBOARD, KEYRING
    if upper.ends_with("_KEY") || upper.contains("_KEY_") {
        return true;
    }

    false
}

/// Redact known secret patterns in a string, replacing them with `[REDACTED]`.
///
/// Patterns matched:
/// - `ghp_` followed by 36+ alphanumeric characters (GitHub PAT)
/// - `github_pat_` followed by 22+ token characters (GitHub fine-grained PAT)
/// - `npm_` followed by 36+ characters (npm token)
/// - `sk-` followed by 20+ characters (API key)
/// - `xoxb-` or `xoxp-` followed by 20+ characters (Slack tokens)
/// - `AKIA` followed by 16+ uppercase alphanumeric characters (AWS access key ID)
/// - JWT-shaped strings with three base64url segments
/// - PEM private key blocks
/// - Base64-like strings >40 contiguous characters from `[A-Za-z0-9+/=]`
pub fn redact_secrets(input: &str) -> String {
    redact(input, detection_view_without_ansi(input), false)
}

/// [`redact_secrets`] for an option or a file name in a record, which is there to
/// say what was used. Ordinary names match two of the patterns, so these ask for
/// more here: "sk-" inside a word, as in "task-", starts no key if the match reads
/// as words, and a JWT contains the start of a JSON object and does not read as
/// words.
///
/// The characters that a record marks ([`is_marked`]) split no secret. The text of
/// a terminal sequence could, and no name needs one, so nothing of the input is
/// shown then.
pub(crate) fn redact_name(input: &str) -> String {
    if input.contains(|c| matches!(c, '\x1B' | '\u{80}'..='\u{9F}')) {
        return "[REDACTED]".to_string();
    }
    let mut detection_input = String::with_capacity(input.len());
    let mut index_map = Vec::with_capacity(input.len());
    for (at, c) in input.char_indices().filter(|&(_, c)| !is_marked(c)) {
        detection_input.push(c);
        index_map.extend(at..at + c.len_utf8());
    }
    redact(input, (detection_input, index_map), true)
}

fn redact(input: &str, (detection_input, index_map): (String, Vec<usize>), name: bool) -> String {
    // First pass: identify spans to redact (start, end) using pattern matching.
    let mut redactions: Vec<(usize, usize)> = Vec::new();

    // Find ghp_ tokens
    find_prefixed_spans(&detection_input, "ghp_", 36, is_alnum, &mut redactions);
    // Find GitHub fine-grained tokens
    find_prefixed_spans(
        &detection_input,
        "github_pat_",
        22,
        is_github_pat_char,
        &mut redactions,
    );
    // Find npm_ tokens
    find_prefixed_spans(
        &detection_input,
        "npm_",
        36,
        is_npm_token_char,
        &mut redactions,
    );
    // Find sk- keys
    let mut keys = Vec::new();
    find_prefixed_spans(&detection_input, "sk-", 20, is_sk_char, &mut keys);
    if name {
        let in_word =
            |at: usize| detection_input[..at].ends_with(|c: char| c.is_ascii_alphabetic());
        keys.retain(|&(at, end)| !in_word(at) || !reads_as_words(&detection_input[at..end]));
    }
    redactions.append(&mut keys);
    // Find Slack-style tokens
    find_prefixed_spans(&detection_input, "xoxb-", 20, is_sk_char, &mut redactions);
    find_prefixed_spans(&detection_input, "xoxp-", 20, is_sk_char, &mut redactions);
    // Find AKIA keys
    find_akia_spans(&detection_input, &mut redactions);
    // Find JWT-shaped strings
    let mut jwts = Vec::new();
    find_jwt_spans(&detection_input, &mut jwts);
    if name {
        // `{"`, or `{` and a space or line break, in base64url.
        let json = |run: &str| run.contains("ey") || run.contains("ew");
        jwts.retain(|&(at, end)| {
            let run = &detection_input[at..end];
            json(run) && !reads_as_words(run)
        });
    }
    redactions.append(&mut jwts);
    // Find PEM private key blocks
    find_private_key_spans(&detection_input, &mut redactions);
    // Find base64 spans >40 chars
    find_base64_spans(&detection_input, &mut redactions);

    if redactions.is_empty() {
        return input.to_string();
    }

    let mut redactions = redactions
        .into_iter()
        .filter_map(|(start, end)| {
            if start >= end || end > index_map.len() {
                return None;
            }
            Some((index_map[start], index_map[end - 1] + 1))
        })
        .collect::<Vec<_>>();

    // Sort by start position and merge overlapping spans
    redactions.sort_by_key(|&(start, _)| start);
    let merged = merge_spans(&redactions);

    // Build result
    let mut result = String::with_capacity(input.len());
    let mut pos = 0;
    for (start, end) in merged {
        if pos < start {
            result.push_str(&input[pos..start]);
        }
        result.push_str("[REDACTED]");
        pos = end;
    }
    if pos < input.len() {
        result.push_str(&input[pos..]);
    }

    result
}

/// Whether no letter follows a digit and no two capitals follow a small letter, as
/// in "Contoso.KeyManagement-v2" and almost never in a random key.
fn reads_as_words(text: &str) -> bool {
    let digit_first = |w: &[u8]| w[0].is_ascii_digit() && w[1].is_ascii_alphabetic();
    let mixed = |w: &[u8]| {
        w[0].is_ascii_lowercase() && w[1].is_ascii_uppercase() && w[2].is_ascii_uppercase()
    };
    let bytes = text.as_bytes();
    !bytes.windows(2).any(digit_first) && !bytes.windows(3).any(mixed)
}

fn detection_view_without_ansi(input: &str) -> (String, Vec<usize>) {
    let bytes = input.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index_map = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1B {
            i = skip_escape_sequence(bytes, i);
            continue;
        }
        output.push(bytes[i]);
        index_map.push(i);
        i += 1;
    }
    (
        String::from_utf8(output).unwrap_or_else(|_| input.to_string()),
        index_map,
    )
}

fn skip_escape_sequence(bytes: &[u8], start: usize) -> usize {
    if start + 1 >= bytes.len() {
        return start + 1;
    }
    match bytes[start + 1] {
        b'[' => {
            let mut i = start + 2;
            while i < bytes.len() && (0x20..=0x3F).contains(&bytes[i]) {
                i += 1;
            }
            if i < bytes.len() && (0x40..=0x7E).contains(&bytes[i]) {
                i + 1
            } else {
                i
            }
        }
        b']' | b'P' | b'X' | b'^' | b'_' => {
            let mut i = start + 2;
            while i < bytes.len() {
                if bytes[i] == 0x07 {
                    return i + 1;
                }
                if bytes[i] == 0x1B && i + 1 < bytes.len() && bytes[i + 1] == b'\\' {
                    return i + 2;
                }
                i += 1;
            }
            i
        }
        // As in a terminal: a second ESC starts again, and a wide character is
        // no part of a sequence.
        0x1B | 0x80.. => start + 1,
        _ => start + 2,
    }
}

fn is_alnum(c: u8) -> bool {
    c.is_ascii_alphanumeric()
}

fn is_npm_token_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'-'
}

fn is_github_pat_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

fn is_sk_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'-' || c == b'_'
}

fn is_base64url_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'-' || c == b'_'
}

fn is_base64_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'+' || c == b'/' || c == b'='
}

fn find_prefixed_spans(
    input: &str,
    prefix: &str,
    min_suffix_len: usize,
    is_valid: fn(u8) -> bool,
    spans: &mut Vec<(usize, usize)>,
) {
    let bytes = input.as_bytes();
    let prefix_bytes = prefix.as_bytes();
    let prefix_len = prefix_bytes.len();

    let mut start = 0;
    while let Some(pos) = find_substr(bytes, prefix_bytes, start) {
        let suffix_start = pos + prefix_len;
        let mut end = suffix_start;
        while end < bytes.len() && is_valid(bytes[end]) {
            end += 1;
        }
        if end - suffix_start >= min_suffix_len {
            spans.push((pos, end));
        }
        start = pos + 1;
    }
}

fn find_akia_spans(input: &str, spans: &mut Vec<(usize, usize)>) {
    let bytes = input.as_bytes();
    let prefix = b"AKIA";

    let mut start = 0;
    while let Some(pos) = find_substr(bytes, prefix, start) {
        let suffix_start = pos + 4;
        let mut end = suffix_start;
        while end < bytes.len() && (bytes[end].is_ascii_uppercase() || bytes[end].is_ascii_digit())
        {
            end += 1;
        }
        if end - suffix_start >= 16 {
            spans.push((pos, end));
        }
        start = pos + 1;
    }
}

fn find_jwt_spans(input: &str, spans: &mut Vec<(usize, usize)>) {
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && !is_base64url_byte(bytes[i]) {
            i += 1;
        }
        let start = i;
        // Any three adjacent segments of 10+ bytes, so "v1.<jwt>" or a
        // trailing '.' cannot hide a JWT; the whole run is redacted.
        let (mut first, mut second, mut segment, mut jwt) = (0, 0, 0, false);
        while i < bytes.len() && (is_base64url_byte(bytes[i]) || bytes[i] == b'.') {
            if bytes[i] == b'.' {
                (first, second, segment) = (second, segment, 0);
            } else {
                segment += 1;
            }
            jwt |= first >= 10 && second >= 10 && segment >= 10;
            i += 1;
        }
        if jwt {
            spans.push((start, i));
        }
    }
}

fn find_private_key_spans(input: &str, spans: &mut Vec<(usize, usize)>) {
    let mut start = 0;
    while let Some(begin_rel) = input[start..].find("-----BEGIN ") {
        let begin = start + begin_rel;
        let Some(header_end_rel) = input[begin..].find("PRIVATE KEY-----") else {
            start = begin + 1;
            continue;
        };
        let body_start = begin + header_end_rel + "PRIVATE KEY-----".len();
        let Some(end_rel) = input[body_start..].find("-----END ") else {
            start = body_start;
            continue;
        };
        let end_start = body_start + end_rel;
        let Some(end_suffix_rel) = input[end_start..].find("PRIVATE KEY-----") else {
            start = end_start + 1;
            continue;
        };
        let end = end_start + end_suffix_rel + "PRIVATE KEY-----".len();
        spans.push((begin, end));
        start = end;
    }
}

fn find_base64_spans(input: &str, spans: &mut Vec<(usize, usize)>) {
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if is_base64_byte(bytes[i]) {
            let start = i;
            let mut has_base64_special = false;
            while i < bytes.len() && is_base64_byte(bytes[i]) {
                if bytes[i] == b'+' || bytes[i] == b'/' || bytes[i] == b'=' {
                    has_base64_special = true;
                }
                i += 1;
            }
            // Only treat as base64 if >40 chars AND contains at least one +, /, or =
            // This avoids false positives on pure hex strings and plain alphanumeric text
            if i - start > 40 && has_base64_special {
                spans.push((start, i));
            }
        } else {
            i += 1;
        }
    }
}

fn find_substr(haystack: &[u8], needle: &[u8], start: usize) -> Option<usize> {
    if needle.is_empty() || start + needle.len() > haystack.len() {
        return None;
    }
    haystack[start..]
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|p| p + start)
}

fn merge_spans(spans: &[(usize, usize)]) -> Vec<(usize, usize)> {
    if spans.is_empty() {
        return Vec::new();
    }
    let mut merged = vec![spans[0]];
    for &(start, end) in &spans[1..] {
        let last = merged.last_mut().unwrap();
        if start <= last.1 {
            last.1 = last.1.max(end);
        } else {
            merged.push((start, end));
        }
    }
    merged
}

/// Collect environment variables, filtering out entries where the key is identified as a secret.
pub fn sanitized_child_env() -> Vec<(OsString, OsString)> {
    std::env::vars_os()
        .filter(|(key, _)| {
            if let Some(name) = key.to_str() {
                !is_secret_env_var(name)
            } else {
                // Drop names we cannot classify safely.
                false
            }
        })
        .collect()
}

/// Fixed recognizer carry limit, independent of line and secret lengths.
const TOKEN_CARRY: usize = 256;
pub const AMBIGUOUS_OUTPUT_MARKER: &str = "[REDACTED: ambiguous output suppressed]";
pub const INCOMPLETE_OUTPUT_MARKER: &str = "[REDACTED: incomplete output suppressed]";

/// Incremental, allocation-free safe display projection. More conservative
/// than the legacy API: oversized ambiguous tokens and all PEM BEGIN blocks
/// are suppressed, including unterminated blocks at EOF. Pattern protection,
/// not full DLP: paths and arbitrary unknown secrets can remain sensitive.
/// Raw export protocol fields are not an audit-safe projection.
#[derive(Default)]
pub struct StreamingRedactor {
    sanitizer: crate::security::sanitize::StreamingSanitizer,
    recognizer: Recognizer,
}
#[derive(Default)]
struct Recognizer {
    token: Token,
    pem: bool,
    pem_end: bool,
    end_match: usize,
    suffix_match: usize,
}
struct Token {
    bytes: [u8; TOKEN_CARRY],
    len: usize,
    overflow: bool,
    begin_match: usize,
}
impl Default for Token {
    fn default() -> Self {
        Self {
            bytes: [0; TOKEN_CARRY],
            len: 0,
            overflow: false,
            begin_match: 0,
        }
    }
}
impl StreamingRedactor {
    pub fn feed(&mut self, bytes: &[u8], mut emit: impl FnMut(&[u8])) {
        let recognizer = &mut self.recognizer;
        for &byte in bytes {
            self.sanitizer
                .push(byte, &mut |clean| recognizer.feed(clean, &mut emit));
        }
    }
    /// Flush when the stream closes, including after root cancellation.
    pub fn finish(&mut self, mut emit: impl FnMut(&[u8])) {
        let recognizer = &mut self.recognizer;
        self.sanitizer
            .finish(&mut |clean| recognizer.feed(clean, &mut emit));
        recognizer.flush(true, &mut emit);
        if recognizer.pem {
            emit(INCOMPLETE_OUTPUT_MARKER.as_bytes());
        }
        *recognizer = Recognizer::default();
    }
}
impl Recognizer {
    fn feed(&mut self, bytes: &[u8], emit: &mut impl FnMut(&[u8])) {
        for &b in bytes {
            if self.pem {
                // Any `-----END <label>-----` line ends the block; the END
                // line must not span a newline, so a later BEGIN can't end it.
                if b == b'\n' {
                    self.end_match = 0;
                    self.pem_end = false;
                    self.suffix_match = 0;
                    emit(b"\n");
                } else if self.pem_end {
                    self.suffix_match = if b == b'-' { self.suffix_match + 1 } else { 0 };
                    if self.suffix_match == 5 {
                        *self = Self::default();
                    }
                } else if advance(b"-----END ", &mut self.end_match, b) {
                    self.pem_end = true;
                }
                continue;
            }
            if b.is_ascii_alphanumeric() || b"_-+/=.".contains(&b) {
                advance(b"-----BEGIN", &mut self.token.begin_match, b);
                if self.token.len < TOKEN_CARRY {
                    self.token.bytes[self.token.len] = b;
                    self.token.len += 1;
                } else if !self.token.overflow {
                    self.token.overflow = true;
                    emit(AMBIGUOUS_OUTPUT_MARKER.as_bytes());
                }
            } else if b == b' ' && self.token.begin_match == b"-----BEGIN".len() {
                // Legacy PEM permits arbitrary header text. Suppress at BEGIN,
                // never wait to collect the header or body.
                if !self.token.overflow {
                    emit(b"[REDACTED]");
                }
                self.token = Token::default();
                self.pem = true;
            } else {
                self.flush(false, emit);
                emit(&[b]);
            }
        }
    }
    fn flush(&mut self, eof: bool, emit: &mut impl FnMut(&[u8])) {
        let bytes = &self.token.bytes[..self.token.len];
        if !self.token.overflow && !bytes.is_empty() {
            if streaming_secret(bytes) {
                emit(b"[REDACTED]");
            } else if eof && unresolved(bytes) {
                emit(INCOMPLETE_OUTPUT_MARKER.as_bytes());
            } else {
                emit(bytes);
            }
        }
        self.token = Token::default();
    }
}
// Bounded prefix automaton; repeated '-' markers require overlap fallback.
fn advance(pattern: &[u8], matched: &mut usize, byte: u8) -> bool {
    let previous = *matched;
    let mut next = (previous + 1).min(pattern.len());
    while next > 0 {
        let start = previous + 1 - next;
        let ok = (0..next).all(|i| {
            let source = start + i;
            let value = if source == previous {
                byte
            } else {
                pattern[source]
            };
            pattern[i] == value
        });
        if ok {
            break;
        }
        next -= 1;
    }
    *matched = next;
    next == pattern.len()
}
/// A token cut by EOF that may hold part of a secret: a full prefix, a JWT
/// start (header, maybe payload) or a long base64 tail not yet showing '+',
/// '/' or '='. A token that merely ends with part of a prefix holds no secret.
fn unresolved(bytes: &[u8]) -> bool {
    let base64_tail = bytes.iter().rev().take_while(|b| is_base64_byte(**b));
    base64_tail.count() > 40
        || [
            b"ghp_".as_slice(),
            b"github_pat_",
            b"npm_",
            b"sk-",
            b"xoxb-",
            b"xoxp-",
            b"AKIA",
            b"-----BEGIN",
            b"eyJ",
        ]
        .iter()
        .any(|prefix| bytes.windows(prefix.len()).any(|w| w == *prefix))
}
fn streaming_secret(bytes: &[u8]) -> bool {
    type Pattern = (&'static [u8], usize, fn(u8) -> bool);
    let patterns: &[Pattern] = &[
        (b"ghp_", 36, is_alnum),
        (b"github_pat_", 22, is_github_pat_char),
        (b"npm_", 36, is_npm_token_char),
        (b"sk-", 20, is_sk_char),
        (b"xoxb-", 20, is_sk_char),
        (b"xoxp-", 20, is_sk_char),
        (b"AKIA", 16, |b| {
            b.is_ascii_uppercase() || b.is_ascii_digit()
        }),
    ];
    for &(prefix, min, valid) in patterns {
        for (index, window) in bytes.windows(prefix.len()).enumerate() {
            if window == prefix
                && bytes[index + prefix.len()..]
                    .iter()
                    .take_while(|b| valid(**b))
                    .count()
                    >= min
            {
                return true;
            }
        }
    }
    let mut i = 0;
    while i < bytes.len() {
        if is_base64url_byte(bytes[i]) {
            // Any three adjacent segments of 10+ bytes, as find_jwt_spans.
            let (mut first, mut second, mut segment) = (0, 0, 0);
            while i < bytes.len() && (is_base64url_byte(bytes[i]) || bytes[i] == b'.') {
                if bytes[i] == b'.' {
                    (first, second, segment) = (second, segment, 0);
                } else {
                    segment += 1;
                }
                if first >= 10 && second >= 10 && segment >= 10 {
                    return true;
                }
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    i = 0;
    while i < bytes.len() {
        let start = i;
        let mut special = false;
        while i < bytes.len() && is_base64_byte(bytes[i]) {
            special |= b"+/=".contains(&bytes[i]);
            i += 1;
        }
        if i - start > 40 && special {
            return true;
        }
        if i == start {
            i += 1;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_secret_exact_matches() {
        assert!(is_secret_env_var("AWS_SECRET_ACCESS_KEY"));
        assert!(is_secret_env_var("GITHUB_TOKEN"));
        assert!(is_secret_env_var("NPM_TOKEN"));
    }

    #[test]
    fn is_secret_case_insensitive() {
        assert!(is_secret_env_var("aws_secret_access_key"));
        assert!(is_secret_env_var("github_token"));
        assert!(is_secret_env_var("Npm_Token"));
    }

    #[test]
    fn is_secret_substring_matches() {
        assert!(is_secret_env_var("MY_SECRET_VALUE"));
        assert!(is_secret_env_var("TOKEN"));
        assert!(is_secret_env_var("PASSWORD"));
        assert!(is_secret_env_var("API_KEY"));
        assert!(is_secret_env_var("AUTH_TOKEN"));
        assert!(is_secret_env_var("DB_PASSWORD"));
        assert!(is_secret_env_var("CLOUD_CREDENTIAL"));
        assert!(is_secret_env_var("ACCESS_KEY_ID"));
        assert!(is_secret_env_var("SECRET_KEY"));
    }

    #[test]
    fn is_secret_credential_delegation_env() {
        assert!(is_secret_env_var("SSH_AUTH_SOCK"));
        assert!(is_secret_env_var("GIT_ASKPASS"));
        assert!(is_secret_env_var("GIT_SSH_COMMAND"));
        assert!(is_secret_env_var("KUBECONFIG"));
        assert!(is_secret_env_var("AWS_PROFILE"));
        assert!(is_secret_env_var("GOOGLE_APPLICATION_CREDENTIALS"));
        assert!(is_secret_env_var("AZURE_CONFIG_DIR"));
        assert!(is_secret_env_var("NODE_OPTIONS"));
        assert!(is_secret_env_var("NPM_CONFIG_USERCONFIG"));
    }

    #[test]
    fn is_secret_non_secret() {
        assert!(!is_secret_env_var("PATH"));
        assert!(!is_secret_env_var("HOME"));
        assert!(!is_secret_env_var("LANG"));
        assert!(!is_secret_env_var("SHELL"));
        assert!(!is_secret_env_var("KEYBOARD_LAYOUT"));
        assert!(!is_secret_env_var("GNOME_KEYRING_CONTROL"));
        assert!(!is_secret_env_var("XKB_DEFAULT_LAYOUT"));
    }

    #[test]
    fn redact_github_pat() {
        let token = ["gh", "p_", "ABCDEFGHIJKLMNOPQRSTUVWXYZ", "abcdefghijklmn"].concat();
        let result = redact_secrets(&format!("token: {token}"));
        assert_eq!(result, "token: [REDACTED]");
    }

    #[test]
    fn redact_npm_token() {
        let token = ["np", "m_", "ABCDEFGHIJKLMNOPQRSTUVWXYZ", "abcdefghijklmn"].concat();
        let result = redact_secrets(&format!("npm: {token}"));
        assert_eq!(result, "npm: [REDACTED]");
    }

    #[test]
    fn redact_github_fine_grained_pat() {
        let token = ["github", "_pat_", "ABCDEFGHIJKLMNOPQRSTUVWXYZ", "_123456"].concat();
        let result = redact_secrets(&format!("token: {token}"));
        assert_eq!(result, "token: [REDACTED]");
    }

    #[test]
    fn redact_sk_key() {
        let key = ["s", "k-", "abcdefghijklmnopqrstuvwxyz"].concat();
        let result = redact_secrets(&format!("key: {key}"));
        assert_eq!(result, "key: [REDACTED]");
    }

    #[test]
    fn redact_aws_key_id() {
        let key = ["AK", "IAIOSFODNN7EXAMPLE1"].concat();
        let result = redact_secrets(&format!("aws: {key}"));
        assert_eq!(result, "aws: [REDACTED]");
    }

    #[test]
    fn redact_jwt() {
        let jwt = [
            "eyJhbGciOiJIUzI1Ni",
            "J9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.",
            "SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c",
        ]
        .concat();
        let result = redact_secrets(&format!("bearer {jwt}"));
        assert_eq!(result, "bearer [REDACTED]");
    }

    #[test]
    fn redact_private_key_block() {
        let key = [
            "-----BEGIN PRIVATE ",
            "KEY-----\nabc\n-----END PRIVATE KEY-----",
        ]
        .concat();
        let result = redact_secrets(&format!("key={key}"));
        assert_eq!(result, "key=[REDACTED]");
    }

    #[test]
    fn redact_base64_long() {
        let b64 = ["ABCDEFGHIJKLMNOPQRST", "UVWXYZabcdefghijk+mnopqrs="].concat();
        assert!(b64.len() > 40);
        let result = redact_secrets(&format!("data: {b64} end"));
        assert_eq!(result, "data: [REDACTED] end");
    }

    #[test]
    fn redact_preserves_short_strings() {
        let input = "hello world PATH=/usr/bin";
        assert_eq!(redact_secrets(input), input);
    }

    #[test]
    fn redact_preserves_normal_text() {
        let input = "This is a normal log message with no secrets.";
        assert_eq!(redact_secrets(input), input);
    }

    #[test]
    fn redact_preserves_pure_hex_string() {
        // SHA-256 hex digests should NOT be redacted (no +, /, or = characters)
        let hex = [
            "e3b0c44298fc1c149afbf4c8996fb924",
            "27ae41e4649b934ca495991b7852b855",
        ]
        .concat();
        assert!(hex.len() > 40);
        let result = redact_secrets(&format!("hash: {hex}"));
        assert_eq!(result, format!("hash: {hex}"));
    }

    #[test]
    fn redact_preserves_long_alphanumeric() {
        // Pure alphanumeric strings >40 chars without base64 specials should not be redacted
        let long_str = ["ABCDEFGHIJKLMNOPQRST", "UVWXYZabcdefghijklmnopqrs"].concat();
        assert!(long_str.len() > 40);
        let result = redact_secrets(&format!("data: {long_str} end"));
        assert_eq!(result, format!("data: {long_str} end"));
    }

    #[test]
    fn sanitized_env_filters_secrets() {
        // This test just verifies the function runs without panic.
        // Actual filtering depends on the running environment.
        let env = sanitized_child_env();
        for (key, _) in &env {
            if let Some(name) = key.to_str() {
                assert!(
                    !is_secret_env_var(name),
                    "secret env var {name} was not filtered"
                );
            }
        }
    }

    #[test]
    fn redact_secrets_after_ansi_strip() {
        use crate::security::sanitize::sanitize_subprocess_output;
        // A GitHub PAT token with ANSI color codes inserted in the middle
        // After sanitize strips the ANSI, the full token pattern should be visible and redacted
        let token = ["gh", "p_", "ABCDEFGHIJKLMNOPQRSTUVWXYZ", "abcdefghijklmn"].concat();
        let with_ansi = format!("secret: \x1B[31m{}\x1B[0m end", token);
        let sanitized = sanitize_subprocess_output(&with_ansi);
        let redacted = redact_secrets(&sanitized);
        assert!(
            !redacted.contains("ghp_"),
            "Token should be redacted but found: {redacted}"
        );
        assert!(redacted.contains("[REDACTED]"));
    }

    #[test]
    fn redact_secret_split_by_sgr_sequence() {
        let input = [
            "gh",
            "p_1234567890abcdefghij",
            "\x1B[31m",
            "klmnopqrstuvwxyz",
        ]
        .concat();
        assert_eq!(redact_secrets(&input), "[REDACTED]");
    }

    #[test]
    fn redact_beside_an_escape_that_starts_no_sequence() {
        let token = ["gh", "p_", "ABCDEFGHIJKLMNOPQRSTUVWXYZ", "abcdefghijklmn"].concat();
        for escape in ["\x1B\u{E9}", "\x1B\u{1F600}", "\x1B\x1B[31m"] {
            for after in ["", " and more"] {
                assert_eq!(
                    redact_secrets(&format!("{escape} {token}{after}")),
                    format!("{escape} [REDACTED]{after}")
                );
            }
            let (start, end) = token.split_at(20);
            let split = redact_secrets(&format!("{start}\x1B\x1B[31m{end}{escape}"));
            assert_eq!(split, format!("[REDACTED]{escape}"));
        }
    }

    #[test]
    fn a_name_in_a_record_stays_readable() {
        for name in [
            "task-management-platform-service",
            "aws-non-destructive-task-automation-advisor-agent",
            "risk-assessment-of-2026-final-version.tar.gz",
            "Desk-README-and-DataModel-changes-v2",
            "Contoso.Infrastructure.Deployment.Automation",
            "KeyManagement.PreviewEnvironment.Configuration2026",
            "IdentityAPI.Oauth2Provider.Configuration",
        ] {
            assert!(redact_secrets(name).contains("[REDACTED]"), "{name}");
            assert_eq!(redact_name(name), name);
        }
        for text in ["", "plain", "a\u{200B}b", "a\tb\n"] {
            assert_eq!(redact_name(text), text);
        }
        // No word ends in this "sk-", so it could be a key.
        assert_eq!(redact_name("sk-management-platform-service"), "[REDACTED]");
    }

    #[test]
    fn a_key_in_a_record_is_found_right_behind_a_letter() {
        for part in ["a1", "aBC"].map(|part| part.repeat(12)) {
            for key in [format!("sk-{part}"), format!("eyJ{part}.{part}.{part}")] {
                for before in ["x", "task-", "a.7", "role%3D"] {
                    let redacted = redact_name(&format!("{before}{key}"));
                    assert!(
                        redacted.ends_with("[REDACTED]"),
                        "{before}{key}: {redacted}"
                    );
                }
            }
        }
    }

    #[test]
    fn nothing_of_a_terminal_sequence_is_in_a_record() {
        for sequence in [
            "\x1B",
            "\x1B[0m",
            "\x1B(B",
            "\x1B]0;title\x07",
            "\u{9B}31m",
            "\u{80}",
            "\u{9F}",
        ] {
            assert_eq!(redact_name(&format!("one{sequence}two")), "[REDACTED]");
        }
        assert_eq!(redact_name("one\u{7F}two\u{A0}"), "one\u{7F}two\u{A0}");
    }

    #[test]
    fn nothing_unseen_splits_a_credential_in_a_record() {
        const PART: &str = "QZ7";
        let (short, long) = (PART.repeat(7), PART.repeat(14));
        for secret in [
            format!("ghp_{long}"),
            format!("github_pat_{long}"),
            format!("npm_{long}"),
            format!("sk-{long}"),
            format!("xoxb-{long}"),
            format!("AKIA{long}"),
            format!("eyJ{short}.eyJ{short}.{short}"),
            // Only the first part of an encrypted JWT is JSON, here with a space.
            format!("eyA{short}.{short}.{short}.{short}.{short}"),
            format!("ewo{short}.{short}.{short}.{short}.{short}"),
            format!("{long}+{long}="),
        ] {
            let (start, end) = secret.split_at(secret.len() / 2);
            for split in ["", "\u{200B}", "\n", "\t", "\0", "\u{FFFD}", "\r\n\u{200B}"] {
                for before in ["", "a ", "\u{E9}=", "x", "7", "x\n", "x\u{200B}"] {
                    for after in ["", " z", "\x07"] {
                        let text = format!("{before}{start}{split}{end}{after}");
                        let redacted = redact_name(&text);
                        assert!(
                            redacted.contains("[REDACTED]") && !redacted.contains(PART),
                            "{text:?} became {redacted:?}"
                        );
                    }
                }
            }
        }
    }
}
