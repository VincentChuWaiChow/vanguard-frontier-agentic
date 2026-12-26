/// Replace control bytes (0x00-0x08, 0x0B-0x0C, 0x0E-0x1F, 0x7F) with U+FFFD.
/// Preserves 0x09 (tab) and 0x0A (newline). All other characters unchanged.
pub fn sanitize_catalog_string(input: &str) -> String {
    input
        .chars()
        .map(|c| {
            if is_disallowed_control(c) {
                '\u{FFFD}'
            } else {
                c
            }
        })
        .collect()
}

/// [`sanitize_catalog_string`] for text that must stay on one line and read as
/// written: line breaks, tabs and invisible or direction-changing characters
/// are replaced too, so untrusted text cannot imitate a line of its own.
pub fn sanitize_line(input: &str) -> String {
    input
        .chars()
        .map(|c| if is_marked(c) { '\u{FFFD}' } else { c })
        .collect()
}

/// What [`sanitize_line`] marks. The mark is one of them, because a lossy
/// conversion also leaves it where bytes were no text.
pub(crate) fn is_marked(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | '\u{2028}' | '\u{2029}' | '\u{FFFD}')
        || is_disallowed_control(c)
        || is_format(c)
}

/// Returns true if the input string contains any control bytes that would be sanitized.
pub fn has_control_bytes(input: &str) -> bool {
    input.chars().any(is_disallowed_control)
}

/// Unicode 15.1 format characters (category Cf) and Default_Ignorable_Code_Point
/// (DerivedCoreProperties.txt): invisible, so the streaming display drops them
/// rather than let one split a credential.
fn is_format(c: char) -> bool {
    matches!(c as u32,
        0x00AD | 0x034F | 0x0600..=0x0605 | 0x061C | 0x06DD | 0x070F | 0x0890..=0x0891
        | 0x08E2 | 0x115F..=0x1160 | 0x17B4..=0x17B5 | 0x180B..=0x180F | 0x200B..=0x200F
        | 0x202A..=0x202E | 0x2060..=0x206F | 0x3164 | 0xFE00..=0xFE0F | 0xFEFF | 0xFFA0
        | 0xFFF0..=0xFFFB | 0x110BD | 0x110CD | 0x13430..=0x1343F | 0x1BCA0..=0x1BCA3
        | 0x1D173..=0x1D17A | 0xE0000..=0xE0FFF)
}

pub(crate) fn is_disallowed_control(c: char) -> bool {
    let b = c as u32;
    b <= 0x08
        || (0x0B..=0x0C).contains(&b)
        || (0x0E..=0x1F).contains(&b)
        || b == 0x7F
        || (0x80..=0x9F).contains(&b)
}

/// Pass through SGR sequences (ESC[ followed by numeric params separated by ; ending with 'm').
/// Strip all other ANSI escape sequences: OSC (ESC]), DCS (ESCP), SOS (ESCX),
/// PM (ESC^), APC (ESC_), and any other CSI sequences not ending in 'm'.
/// Preserve all non-escape content.
pub fn sanitize_subprocess_output(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    while i < len {
        if bytes[i] == 0x1B {
            // ESC found
            if i + 1 < len {
                match bytes[i + 1] {
                    b'[' => {
                        // CSI sequence - parse parameters
                        let start = i;
                        i += 2; // skip ESC[
                                // Collect parameter bytes (0x30-0x3F) and intermediate (0x20-0x2F)
                        while i < len && bytes[i] >= 0x20 && bytes[i] <= 0x3F {
                            i += 1;
                        }
                        // Final byte (0x40-0x7E)
                        if i < len && bytes[i] >= 0x40 && bytes[i] <= 0x7E {
                            let final_byte = bytes[i];
                            i += 1;
                            if final_byte == b'm' {
                                // SGR sequence - keep it
                                result.push_str(&input[start..i]);
                            }
                            // else: non-SGR CSI sequence - strip it
                        }
                        // else: malformed - just skip what we consumed
                    }
                    b']' => {
                        // OSC sequence - skip until ST (ESC\ or BEL)
                        i += 2;
                        while i < len {
                            if bytes[i] == 0x07 {
                                i += 1;
                                break;
                            }
                            if bytes[i] == 0x1B && i + 1 < len && bytes[i + 1] == b'\\' {
                                i += 2;
                                break;
                            }
                            i += 1;
                        }
                    }
                    b'P' | b'X' | b'^' | b'_' => {
                        // DCS, SOS, PM, APC - skip until ST (ESC\ or BEL)
                        i += 2;
                        while i < len {
                            if bytes[i] == 0x1B && i + 1 < len && bytes[i + 1] == b'\\' {
                                i += 2;
                                break;
                            }
                            if bytes[i] == 0x07 {
                                i += 1;
                                break;
                            }
                            i += 1;
                        }
                    }
                    // A terminal restarts the sequence at a second ESC, and a wide
                    // character is no part of one.
                    0x1B | 0x80.. => i += 1,
                    _ => {
                        // Other ESC sequences (e.g., ESC( ESC) etc.) - strip 2 bytes
                        i += 2;
                    }
                }
            } else {
                // Lone ESC at end - skip it
                i += 1;
            }
        } else {
            // Regular character - keep it
            // Handle multi-byte UTF-8 properly
            let c = input[i..].chars().next().unwrap();
            if !is_disallowed_control(c) {
                result.push(c);
            }
            i += c.len_utf8();
        }
    }

    result
}

// Fixed-state sanitizer for safe streaming display. Unlike the legacy API,
// strips even SGR and removes controls before credential recognition.
#[derive(Default)]
pub(crate) struct StreamingSanitizer {
    escape: u8,
    utf8: [u8; 4],
    len: usize,
    needed: usize,
}
impl StreamingSanitizer {
    pub(crate) fn push(&mut self, byte: u8, emit: &mut impl FnMut(&[u8])) {
        match self.escape {
            // A wide character is no part of a sequence.
            1 if byte >= 0x80 => self.escape = 0,
            1 => {
                self.escape = match byte {
                    // A terminal restarts the sequence at a second ESC.
                    0x1b => 1,
                    b'[' => 2,
                    b']' | b'P' | b'X' | b'^' | b'_' => 3,
                    _ => 0,
                };
                return;
            }
            2 if (0x20..=0x7e).contains(&byte) => {
                if byte >= 0x40 {
                    self.escape = 0;
                }
                return;
            }
            // A byte that cannot continue a CSI ends it and is processed
            // normally, so a following ESC or newline is not swallowed.
            2 => self.escape = 0,
            // An unterminated string sequence ends at the line.
            3 | 4 if byte == b'\n' => self.escape = 0,
            3 => {
                if byte == 7 {
                    self.escape = 0;
                } else if byte == 0x1b {
                    self.escape = 4;
                }
                return;
            }
            4 => {
                self.escape = if byte == b'\\' || byte == 7 {
                    0
                } else if byte == 0x1b {
                    4
                } else {
                    3
                };
                return;
            }
            _ => {}
        }
        if byte == 0x1b {
            self.escape = 1;
            return;
        }
        // An inserted NUL/CR cannot create an artificial key delimiter.
        if byte < 0x20 && byte != b'\n' && byte != b'\t' || byte == 0x7f {
            return;
        }
        if self.len > 0 {
            if (0x80..=0xbf).contains(&byte) {
                self.utf8[self.len] = byte;
                self.len += 1;
                if self.len == self.needed {
                    match std::str::from_utf8(&self.utf8[..self.len]) {
                        Ok(s) if !s.chars().any(|c| is_disallowed_control(c) || is_format(c)) => {
                            emit(s.as_bytes())
                        }
                        Ok(_) => {}
                        Err(_) => emit("�".as_bytes()),
                    }
                    self.len = 0;
                }
                return;
            }
            self.len = 0;
            emit("�".as_bytes());
        }
        if byte.is_ascii() {
            emit(&[byte]);
        } else {
            self.needed = match byte {
                0xc2..=0xdf => 2,
                0xe0..=0xef => 3,
                0xf0..=0xf4 => 4,
                _ => {
                    emit("�".as_bytes());
                    return;
                }
            };
            self.utf8[0] = byte;
            self.len = 1;
        }
    }
    pub(crate) fn finish(&mut self, emit: &mut impl FnMut(&[u8])) {
        if self.len > 0 {
            emit("�".as_bytes());
        }
        self.len = 0;
        self.escape = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_preserves_normal_text() {
        assert_eq!(sanitize_catalog_string("hello world"), "hello world");
    }

    #[test]
    fn sanitize_preserves_tab_and_newline() {
        assert_eq!(sanitize_catalog_string("a\tb\nc"), "a\tb\nc");
    }

    #[test]
    fn sanitize_replaces_null() {
        assert_eq!(sanitize_catalog_string("a\x00b"), "a\u{FFFD}b");
    }

    #[test]
    fn sanitize_replaces_control_range() {
        // 0x01 through 0x08
        let input = "a\x01\x02\x03\x04\x05\x06\x07\x08b";
        let result = sanitize_catalog_string(input);
        assert_eq!(
            result,
            "a\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}b"
        );
    }

    #[test]
    fn sanitize_replaces_0b_0c() {
        assert_eq!(sanitize_catalog_string("a\x0B\x0Cb"), "a\u{FFFD}\u{FFFD}b");
    }

    #[test]
    fn sanitize_replaces_0e_through_1f() {
        let input = "\x0E\x0F\x10\x1F";
        let result = sanitize_catalog_string(input);
        assert_eq!(result, "\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}");
    }

    #[test]
    fn sanitize_replaces_del() {
        assert_eq!(sanitize_catalog_string("a\x7Fb"), "a\u{FFFD}b");
    }

    #[test]
    fn sanitize_replaces_c1_controls() {
        assert_eq!(sanitize_catalog_string("a\u{009B}b"), "a\u{FFFD}b");
    }

    #[test]
    fn has_control_bytes_detects_null() {
        assert!(has_control_bytes("hello\x00world"));
    }

    #[test]
    fn has_control_bytes_clean_string() {
        assert!(!has_control_bytes("hello\tworld\n"));
    }

    #[test]
    fn subprocess_preserves_sgr() {
        let input = "\x1B[31mred\x1B[0m normal";
        let result = sanitize_subprocess_output(input);
        assert_eq!(result, "\x1B[31mred\x1B[0m normal");
    }

    #[test]
    fn subprocess_preserves_complex_sgr() {
        let input = "\x1B[1;32;48;5;196mtext\x1B[0m";
        let result = sanitize_subprocess_output(input);
        assert_eq!(result, "\x1B[1;32;48;5;196mtext\x1B[0m");
    }

    #[test]
    fn subprocess_strips_cursor_movement() {
        let input = "before\x1B[2Aafter";
        let result = sanitize_subprocess_output(input);
        assert_eq!(result, "beforeafter");
    }

    #[test]
    fn subprocess_strips_osc() {
        let input = "before\x1B]0;title\x07after";
        let result = sanitize_subprocess_output(input);
        assert_eq!(result, "beforeafter");
    }

    #[test]
    fn subprocess_strips_dcs() {
        let input = "before\x1BPdata\x1B\\after";
        let result = sanitize_subprocess_output(input);
        assert_eq!(result, "beforeafter");
    }

    #[test]
    fn subprocess_strips_apc() {
        let input = "before\x1B_data\x1B\\after";
        let result = sanitize_subprocess_output(input);
        assert_eq!(result, "beforeafter");
    }

    #[test]
    fn subprocess_strips_c1_controls() {
        let input = "before\u{009B}31mafter";
        let result = sanitize_subprocess_output(input);
        assert_eq!(result, "before31mafter");
    }

    #[test]
    fn subprocess_preserves_plain_text() {
        let input = "hello world\nline 2";
        assert_eq!(sanitize_subprocess_output(input), input);
    }

    #[test]
    fn subprocess_second_esc_restarts_the_sequence() {
        let input = "hello\x1b\x1b]8;;https://user:pw@host/\x07link";
        assert_eq!(sanitize_subprocess_output(input), "hellolink");
    }

    #[test]
    fn subprocess_keeps_a_wide_character_after_an_escape() {
        for wide in ["\u{E9}", "\u{2014}", "\u{1F600}"] {
            let input = format!("before\x1B{wide}after\x1B{wide}");
            assert_eq!(
                sanitize_subprocess_output(&input),
                format!("before{wide}after{wide}")
            );
        }
    }
}
