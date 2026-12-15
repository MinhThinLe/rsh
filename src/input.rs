use std::sync::mpsc::Sender;

use crate::shell::ShellEvent;

pub enum Input {
    Newline,
    Eof,
    Line(String),
}

pub fn input_thread(sender: Sender<ShellEvent>) {
    std::thread::spawn(move || {
        let mut line = String::new();
        loop {
            match std::io::stdin().read_line(&mut line) {
                Ok(0) => {
                    if sender.send(ShellEvent::Input(Input::Eof)).is_err() {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                Ok(_) => {
                    let event = if line.trim().is_empty() {
                        Input::Newline
                    } else {
                        Input::Line(line.clone())
                    };
                    if sender.send(ShellEvent::Input(event)).is_err() {
                        break;
                    }
                }
                Err(err) if err.kind() == std::io::ErrorKind::Interrupted => {}
                Err(err) => {
                    eprintln!("Failed to read from stdin: {err}");
                    break;
                }
            }

            line.clear();
        }
    });
}
