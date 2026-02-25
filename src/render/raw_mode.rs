use crossterm::{
    cursor::{self, MoveTo},
    execute,
    style::ResetColor,
    terminal,
};

pub fn cleanup_terminal(stdout: &mut std::io::Stdout) {
    execute!(
        stdout,
        ResetColor,
        cursor::Show,
        terminal::Clear(terminal::ClearType::All),
        MoveTo(0, 0)
    )
    .unwrap();

    terminal::disable_raw_mode().unwrap();
}
