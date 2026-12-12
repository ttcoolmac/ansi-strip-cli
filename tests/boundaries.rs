use ansistrip::strip;

#[test]
fn incomplete_osc_consumes_rest() {
    let report = strip("head\x1b]0;unterminated");
    assert_eq!(report.text, "head");
    assert_eq!(report.count_for("OSC:incomplete"), 1);
}

#[test]
fn lone_escape_is_removed() {
    let report = strip("ab\x1b");
    assert_eq!(report.text, "ab");
    assert_eq!(report.count_for("ESC:lone"), 1);
}

#[test]
fn esc_backslash_is_single_sequence() {
    let report = strip("a\x1b\\b");
    assert_eq!(report.text, "ab");
    assert_eq!(report.count_for("ESC:st"), 1);
}
