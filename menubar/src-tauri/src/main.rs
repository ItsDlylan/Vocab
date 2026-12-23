#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("hook") => vocab_lib::hook(),
        Some("connect-claude") => vocab_lib::connect_claude(),
        _ => vocab_lib::run(),
    }
}
