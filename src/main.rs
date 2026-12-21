#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

#[cfg(windows)]
mod audio;
#[cfg(windows)]
mod ui;

#[cfg(windows)]
fn main() {
    if let Err(error) = ui::run() {
        ui::show_fatal(&error);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Arctify is a Windows desktop application. Core policy tests can run here.");
}
