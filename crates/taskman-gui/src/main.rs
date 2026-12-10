#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod design;
mod ui;

fn main() {
    ui::run();
}
