#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod audio;
mod platform;
fn main() {
    platform::run();
}
