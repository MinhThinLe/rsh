use std::io::{PipeWriter, Write};
use std::process::{Command, Stdio, exit};
use std::sync::mpsc::Sender;

use crate::input::Input;
#[cfg(target_os = "windows")]
use crate::platforms::is_windows_cmd_builtin;
use crate::platforms::{
    LINE_ENDING, change_directory, configure_background_command, get_process_name,
};
use crate::shell::{Shell, ShellEvent};
use crate::tokenizer::{Args, Tokens};

pub type BuiltinCommand = Box<dyn Fn(&Shell, &Args)>;

pub struct ChildProcess {
    id: u32,
    stdin: Option<PipeWriter>,
    is_background: bool,
}

impl ChildProcess {
    fn close_stdin(&mut self) {
        self.stdin = None;
    }

    pub const fn is_foreground(&self) -> bool {
        !self.is_background
    }

    pub const fn id(&self) -> u32 {
        self.id
    }

    pub fn handle_input(&mut self, input: Input) -> std::io::Result<()> {
        let Some(ref mut stdin) = self.stdin else {
            return Ok(());
        };

        match input {
            Input::Eof => {
                self.close_stdin();
                Ok(())
            }
            Input::Newline => stdin.write_all(LINE_ENDING),
            Input::Line(line) => stdin.write_all(line.as_bytes()),
        }
    }
}

pub fn get_builtin_handle(command: &str) -> Option<BuiltinCommand> {
    match command {
        "exit" => Some(Box::new(exit_handle)),
        "list" => Some(Box::new(list_processes_handle)),
        "cd" => Some(Box::new(change_directory_handle)),
        "export" => Some(Box::new(export_env_var_handle)),
        "unset" => Some(Box::new(unset_env_var_handle)),
        _ => None,
    }
}

fn exit_handle(_shell: &Shell, _args: &Args) {
    exit(0)
}

fn list_processes_handle(shell: &Shell, _args: &Args) {
    println!("processess");
    for process in &shell.processess {
        let process_name = get_process_name(*process);
        println!("\t{process}\t{process_name}");
    }
}

fn change_directory_handle(_shell: &Shell, args: &Args) {
    if args.0.is_empty() {
        let Some(home_dir) = std::env::home_dir() else {
            println!("No home dir?");
            return;
        };
        change_directory(home_dir);
        return;
    }

    if args.0.len() > 1 {
        println!("Too many arguments");
        return;
    }
    change_directory(&args.0[0]);
}

fn export_env_var_handle(shell: &Shell, args: &Args) {
    let Some(var) = args.0.first() else {
        println!("Supply an argument in the form VAR=value");
        return;
    };
    let Some((name, value)) = var.split_once('=') else {
        println!("No =");
        return;
    };

    #[cfg(target_os = "windows")]
    let _ = shell;
    #[cfg(not(target_os = "windows"))]
    if !shell.processess.is_empty() {
        println!(
            "Attempting to set an environment variable while a child process is running, chaos may ensue"
        );
    }
    unsafe {
        std::env::set_var(name, value);
    }
}

fn unset_env_var_handle(shell: &Shell, args: &Args) {
    #[cfg(target_os = "windows")]
    let _ = shell;
    #[cfg(not(target_os = "windows"))]
    if !args.0.is_empty() && !shell.processess.is_empty() {
        println!(
            "Attempting to unset an environment variable while a child process is running, chaos may ensue"
        );
    }

    for var_name in &args.0 {
        unsafe {
            std::env::remove_var(var_name);
        }
    }
}

pub fn spawn_child(command: Tokens, sender: Sender<ShellEvent>) -> bool {
    let is_background = command.is_background_process();
    let (mut command, stdin) = create_command(command);

    let mut process = match command.spawn() {
        Ok(child) => child,
        Err(err) => {
            eprintln!("{err}");
            return false;
        }
    };

    let child = ChildProcess {
        stdin,
        id: process.id(),
        is_background,
    };

    std::thread::spawn(move || {
        sender
            .send(ShellEvent::NewChild(child))
            .expect("Unable to send an event");
        process.wait().expect("Err lol");
        sender
            .send(ShellEvent::ChildExited(process.id()))
            .expect("Unable to send an event");
    });

    true
}

fn create_command(tokens: Tokens) -> (Command, Option<PipeWriter>) {
    let is_background = tokens.is_background_process();
    let (reader, writer) = std::io::pipe().expect("Failed to create a new pipe");
    let mut command = build_base_command(tokens.command());

    command.stdin(if is_background {
        Stdio::null()
    } else {
        reader.into()
    });
    command.stdout(get_io_source(is_background));
    command.stderr(get_io_source(is_background));
    command.args(tokens.into_args().0);

    if is_background {
        configure_background_command(&mut command);
    }

    (command, if is_background { None } else { Some(writer) })
}

fn build_base_command(program: &str) -> Command {
    #[cfg(target_os = "windows")]
    if is_windows_cmd_builtin(program) {
        let mut cmd = Command::new("cmd");
        cmd.args(["/C", program]);
        return cmd;
    }

    Command::new(program)
}

fn get_io_source(is_background: bool) -> Stdio {
    if is_background {
        Stdio::null()
    } else {
        Stdio::inherit()
    }
}
