mod assets;
mod core;
mod entry;
mod helper;
mod render;

use entry::menu::MenuResult;
use entry::render::run;

fn main() {
    match run() {
        MenuResult::Start => {
            core::session::Session::start();
        }
        MenuResult::Options => {
            println!("Options selected.");
        }
        MenuResult::Exit => {
            println!("Goodbye!");
        }
    }
}
