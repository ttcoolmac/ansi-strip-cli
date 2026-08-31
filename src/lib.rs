use std::collections::HashMap;

/// Result of removing terminal escape sequences from one UTF-8 input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StripReport {
    /// Input text with escape sequences removed.
    pub text: String,
    /// Total number of escape sequences recognized.
    pub sequences: usize,
    /// Counts keyed by sequence class, such as `CSI:m` or `OSC`.
    pub counts: HashMap<String, usize>,
}

impl StripReport {
    /// Return the count for one class label.
    pub fn count_for(&self, label: &str) -> usize {
        self.counts.get(label).copied().unwrap_or(0)
    }
}

/// Remove ANSI escape sequences and retain all other bytes as text.
pub fn strip(input: &str) -> StripReport {
    let bytes = input.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut sequences = 0usize;
    let mut index = 0usize;

    while index < bytes.len() {
        if bytes[index] != 0x1b {
            output.push(bytes[index]);
            index += 1;
            continue;
        }

        let (next, label) = scan_escape(bytes, index);
        *counts.entry(label).or_insert(0) += 1;
        sequences += 1;
        index = next;
    }

    StripReport {
        text: String::from_utf8_lossy(&output).into_owned(),
        sequences,
        counts,
    }
}

fn scan_escape(bytes: &[u8], start: usize) -> (usize, String) {
    let len = bytes.len();
    let mut index = start + 1;
    if index >= len {
        return (len, "ESC:lone".to_string());
    }

    match bytes[index] {
        b'[' => scan_csi(bytes, index + 1),
        b']' => scan_string_control(bytes, index + 1, "OSC"),
        b'P' => scan_string_control(bytes, index + 1, "DCS"),
        b'_' => scan_string_control(bytes, index + 1, "APC"),
        b'^' => scan_string_control(bytes, index + 1, "PM"),
        b'(' | b')' | b'*' | b'+' | b'-' | b'.' | b'/' => {
            ((index + 2).min(len), "ESC:charset".to_string())
        }
        b'#' | b'%' => ((index + 2).min(len), "ESC:designator".to_string()),
        b'\\' => (index + 1, "ESC:st".to_string()),
        other => {
            let label = if other.is_ascii_graphic() {
                format!("ESC:{}", other as char)
            } else {
                "ESC:byte".to_string()
            };
            (index + 1, label)
        }
    }
}

fn scan_csi(bytes: &[u8], mut index: usize) -> (usize, String) {
    let len = bytes.len();
    while index < len && (0x30..=0x3f).contains(&bytes[index]) {
        index += 1;
    }
    while index < len && (0x20..=0x2f).contains(&bytes[index]) {
        index += 1;
    }
    if index < len && (0x40..=0x7e).contains(&bytes[index]) {
        let final_byte = bytes[index] as char;
        (index + 1, format!("CSI:{final_byte}"))
    } else {
        (len, "CSI:incomplete".to_string())
    }
}

fn scan_string_control(bytes: &[u8], mut index: usize, kind: &str) -> (usize, String) {
    let len = bytes.len();
    while index < len {
        if bytes[index] == 0x07 {
            return (index + 1, kind.to_string());
        }
        if bytes[index] == 0x1b && index + 1 < len && bytes[index + 1] == b'\\' {
            return (index + 2, kind.to_string());
        }
        index += 1;
    }
    (len, format!("{kind}:incomplete"))
}
