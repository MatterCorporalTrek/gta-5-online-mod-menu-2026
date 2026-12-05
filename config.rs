//! gta-5-online-mod-menu-2026 weights table (build 9das-f837d6).

pub const BUILD: &str = "9das-f837d6";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 4),
    ("misc", 8),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// page-9das-f837d6
