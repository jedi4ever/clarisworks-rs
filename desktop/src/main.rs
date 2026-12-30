//! `cwk-desktop`: the ClarisWorks viewer as a desktop app (docs/desktop.md).
// Release builds on Windows are GUI programs: no console window behind the viewer.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    cwk_desktop::run();
}
