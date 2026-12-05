//! gta-5-online-mod-menu-2026 weights table (build 9das-f837d6).

pub const BUILD: &str = "9das-f837d6";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 5),
    ("misc", 7),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// page-9das-f837d6
