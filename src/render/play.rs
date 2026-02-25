use crossterm::{
    cursor,
    event::{self, Event, KeyCode},
    execute,
    style::Print,
    terminal::{self, ClearType},
};
use std::{
    ffi::c_ushort,
    io::{Write, stdout},
};

use crate::{core::session::Session, render::raw_mode::cleanup_terminal};

pub fn run(session: &mut Session) {
    let mut stdout = stdout();

    terminal::enable_raw_mode().unwrap();
    execute!(stdout, cursor::Hide).unwrap();

    let (width, height) = terminal::size().unwrap();

    loop {
        // Clear setiap frame
        execute!(stdout, terminal::Clear(ClearType::All)).unwrap();

        // Judul kiri
        execute!(stdout, cursor::MoveTo(1, 1)).unwrap();
        print!("LEFT PANEL");
        execute!(stdout, cursor::MoveTo(1, 2)).unwrap();
        print!("LEFT PANEL");

        // Judul kanan
        execute!(stdout, cursor::MoveTo(0, 0)).unwrap();
        // println!("{:?}", session.get_all());

        execute!(
            stdout,
            cursor::MoveTo(0, 3),
            Print(format!("Kader jabar : {}", session.get_info_jabar()))
        )
        .unwrap();

        stdout.flush().unwrap();

        // Input handling
        if let Event::Key(key_event) = event::read().unwrap() {
            if key_event.code == KeyCode::Esc {
                break;
            }
            if key_event.code == KeyCode::Enter {
                session
                    .recrut(
                        20,
                        crate::core::session::Entity::PKI,
                        crate::core::session::ProvinceEnum::JawaBarat,
                    )
                    .unwrap();
                execute!(
                    stdout,
                    cursor::MoveTo(0, 3),
                    Print(format!("Kader jabar : {}", session.get_info_jabar()))
                )
                .unwrap();
            }
        }
    }

    cleanup_terminal(&mut stdout);
}

