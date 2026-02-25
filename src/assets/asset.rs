use std::io::Stdout;

use crossterm::{
    cursor::MoveTo,
    execute,
    style::{self, Print, ResetColor, SetForegroundColor},
};

pub fn title(stdout: &mut Stdout, width: u16, start_y: i32) -> usize {
    let x = (width - 65) / 2;

    execute!(stdout, SetForegroundColor(style::Color::Red)).unwrap();

    execute!(
        stdout,
        MoveTo(x, 1),
        Print("⠀⠀⠀⠀⢸⣿⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠘⡿⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣶⠀⠀⠘⡿⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀")
    )
    .unwrap();
    execute!(
        stdout,
        MoveTo(x, 2),
        Print("⠀⠀⣀⣤⢾⣿⠀⠀⢀⣤⢶⣦⣀⠀⠀⣶⣆⣤⣶⣦⣀⣴⣶⡀⠀⢰⣶⠀⠀⣶⣶⣠⣶⣶⡀⠀⠀⣀⣤⣶⣶⡀⠀⣠⣿⣿⣶⠀⢰⣶⠀⠀⢀⣤⢶⣦⣀⠀⠀⣶⣶⣠⣶⣶⡀")
    )
    .unwrap();
    execute!(
        stdout,
        MoveTo(x, 3),
        Print("⢠⣿⠟⠀⢸⣿⠀⢀⣿⠁⠀⠈⣿⣧⠀⣿⡏⠀⢹⣿⠀⠈⣿⡇⠀⢸⣿⠀⠀⣿⡏⠀⠈⣿⡇⠀⠉⠀⠀⢸⣿⡇⠀⠀⣿⡇⠀⠀⢸⣿⠀⢀⣿⠁⠀⠈⣿⣧⠀⣿⡏⠀⠈⣿⡇")
    )
    .unwrap();
    execute!(
        stdout,
        MoveTo(x, 4),
        Print("⣿⣿⠀⠀⢸⣿⠀⠸⣿⡄⠀⠀⣿⣿⠀⣿⡇⠀⢸⣿⠀⠀⣿⡇⠀⢸⣿⠀⠀⣿⡇⠀⠀⣿⡇⠀⣀⣶⠟⠁⣿⡇⠀⠀⣿⡇⠀⠀⢸⣿⠀⠸⣿⡄⠀⠀⣿⣿⠀⣿⡇⠀⠀⣿⡇")
    )
    .unwrap();
    execute!(
        stdout,
        MoveTo(x, 5),
        Print("⠹⣿⣤⣤⠾⣿⡤⠀⠻⣿⣤⣤⠿⠁⠀⣿⡇⠀⢸⣿⠀⠀⣿⡇⠀⢸⣿⠀⠀⣿⡇⠀⠀⣿⡇⠀⣿⣧⣤⡴⣿⣧⠀⠀⢿⣷⠔⠀⢸⣿⠀⠀⠻⣿⣤⣤⠿⠁⠀⣿⡇⠀⠀⣿⡇")
    )
    .unwrap();

    execute!(stdout, ResetColor).unwrap();
    start_y as usize + 8
}
