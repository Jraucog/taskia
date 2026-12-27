#![allow(clippy::needless_pass_by_value)]

mod api;
mod app;
mod audio;
mod components;
mod state;
mod views;

use leptos::mount::mount_to_body;

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(app::App);
}
