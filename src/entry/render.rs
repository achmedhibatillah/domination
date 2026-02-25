use crossterm::{
    cursor::{self, MoveTo},
    event::{self, Event, KeyCode},
    execute,
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
    terminal,
};

use std::io::{Write, stdout};

use crate::{assets::asset::title, entry::menu::MenuResult, render::raw_mode::cleanup_terminal};

pub fn run() -> MenuResult {
    let mut stdout = stdout();

    terminal::enable_raw_mode().unwrap();
    execute!(stdout, cursor::Hide).unwrap();

    let menu_items = ["Start Game", "Options", "Exit"];
    let mut selected_index = 0;

    loop {
        let (width, _) = terminal::size().unwrap();

        execute!(
            stdout,
            terminal::Clear(terminal::ClearType::All),
            MoveTo(0, 0)
        )
        .unwrap();

        let title_lines = title(&mut stdout, width, 1);
        let box_width = 20;
        let x = width.saturating_sub(box_width) / 2;

        for (i, item) in menu_items.iter().enumerate() {
            let y = (title_lines + i) as u16;
            execute!(stdout, MoveTo(x, y)).unwrap();

            if i == selected_index {
                let content = format!("> {} <", item);
                let centered = format!("{:^20}", content);

                execute!(
                    stdout,
                    SetForegroundColor(Color::Black),
                    SetBackgroundColor(Color::Yellow),
                    Print(centered),
                    ResetColor
                )
                .unwrap();
            } else {
                let centered = format!("{:^20}", item);

                execute!(
                    stdout,
                    SetForegroundColor(Color::Yellow),
                    SetBackgroundColor(Color::Red),
                    Print(centered),
                    ResetColor
                )
                .unwrap();
            }
        }

        stdout.flush().unwrap();

        if let Event::Key(key_event) = event::read().unwrap() {
            match key_event.code {
                KeyCode::Up => {
                    selected_index = selected_index.saturating_sub(1);
                }
                KeyCode::Down => {
                    if selected_index < menu_items.len() - 1 {
                        selected_index += 1;
                    }
                }
                KeyCode::Enter => {
                    cleanup_terminal(&mut stdout);
                    return match selected_index {
                        0 => MenuResult::Start,
                        1 => MenuResult::Options,
                        2 => MenuResult::Exit,
                        _ => MenuResult::Exit,
                    };
                }
                KeyCode::Esc => {
                    cleanup_terminal(&mut stdout);
                    return MenuResult::Exit;
                }
                _ => {}
            }
        }
    }
}
