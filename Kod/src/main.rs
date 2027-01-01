#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]
mod glass;
mod model;
mod ui;
#[cfg(windows)]
mod win;
#[cfg(windows)]
fn main() {
    win::run()
}
#[cfg(not(windows))]
mod preview;
#[cfg(not(windows))]
fn main() {
    preview::run()
}
#[cfg(test)]
mod tests;
