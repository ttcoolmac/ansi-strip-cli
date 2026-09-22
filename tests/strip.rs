use ansistrip::strip;

#[test]
fn removes_sgr_and_counts_final_byte() {
    let input = "\x1b[31merror\x1b[0m: disk full";
    let report = strip(input);
    assert_eq!(report.text, "error: disk full");
    assert_eq!(report.sequences, 2);
    assert_eq!(report.count_for("CSI:m"), 2);
}

#[test]
fn removes_osc_with_bel_and_st() {
    let input = "a\x1b]0;title\x07b\x1b]8;;https://logs.invalid\x1b\\c";
    let report = strip(input);
    assert_eq!(report.text, "abc");
    assert_eq!(report.sequences, 2);
    assert_eq!(report.count_for("OSC"), 2);
}

#[test]
fn incomplete_csi_is_consumed() {
    let report = strip("start\x1b[31");
    assert_eq!(report.text, "start");
    assert_eq!(report.count_for("CSI:incomplete"), 1);
}

#[test]
fn charset_designator_is_removed() {
    let report = strip("\x1b(Bplain");
    assert_eq!(report.text, "plain");
    assert_eq!(report.count_for("ESC:charset"), 1);
}

#[test]
fn utf8_text_is_preserved() {
    let report = strip("héllo \x1b[1m世界\x1b[0m");
    assert_eq!(report.text, "héllo 世界");
    assert_eq!(report.sequences, 2);
}
