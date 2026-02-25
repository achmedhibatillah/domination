mod assets;
mod core;
mod game;
mod helper;
mod render;

use game::entry::run;
use game::menu::MenuResult;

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
