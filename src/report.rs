//! Field-level comparison between two permission modes.

use crate::mode::Mode;

#[derive(Debug, PartialEq, Eq)]
pub struct FieldDiff {
    pub label: &'static str,
    pub expected: bool,
    pub actual: bool,
}

const FIELDS: [(&str, u32); 12] = [
    ("setuid", 0o4000),
    ("setgid", 0o2000),
    ("sticky", 0o1000),
    ("user.read", 0o400),
    ("user.write", 0o200),
    ("user.exec", 0o100),
    ("group.read", 0o040),
    ("group.write", 0o020),
    ("group.exec", 0o010),
    ("other.read", 0o004),
    ("other.write", 0o002),
    ("other.exec", 0o001),
];

pub fn diff(expected: Mode, actual: Mode) -> Vec<FieldDiff> {
    FIELDS
        .iter()
        .filter_map(|(label, bit)| {
            let want = expected.bits() & bit != 0;
            let got = actual.bits() & bit != 0;
            if want == got {
                None
            } else {
                Some(FieldDiff { label, expected: want, actual: got })
            }
        })
        .collect()
}

pub fn describe(diffs: &[FieldDiff]) -> Vec<String> {
    diffs
        .iter()
        .map(|item| {
            format!(
                "{} expected={} actual={}",
                item.label,
                on_off(item.expected),
                on_off(item.actual)
            )
        })
        .collect()
}

pub fn exit_code(diffs: &[FieldDiff]) -> i32 {
    if diffs.is_empty() {
        0
    } else {
        1
    }
}

fn on_off(value: bool) -> &'static str {
    if value {
        "set"
    } else {
        "clear"
    }
}
