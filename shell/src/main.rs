
use std::env;
use std::io::{stdin, stdout, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};

fn main() {
    loop {
        print!("> ");
        stdout().flush().unwrap();

        let mut input = String::new();

        if stdin().read_line(&mut input).is_err() {
            eprintln!("Failed to read input");
            continue;
        }

        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        let mut commands = input.split('|').peekable();
        let mut previous_command: Option<Child> = None;

        while let Some(command) = commands.next() {
            let mut parts = command.trim().split_whitespace();

            let command = parts.next().unwrap_or("");

            if command.is_empty() {
                continue;
            }

            let args = parts;

            match command {
                "cd" => {
                    if commands.peek().is_some() {
                        eprintln!("cd cannot be used in a pipeline");
                        previous_command = None;
                        break;
                    }

                    let new_dir = args.peekable().peek().map_or("/", |x| *x);

                    if let Err(e) = env::set_current_dir(Path::new(new_dir)) {
                        eprintln!("cd: {}", e);
                    }

                    previous_command = None;
                }

                "exit" => return,

                command => {
                    let stdin = previous_command.map_or(
                        Stdio::inherit(),
                        |output: Child| {
                            Stdio::from(output.stdout.unwrap())
                        },
                    );

                    let stdout = if commands.peek().is_some() {
                        Stdio::piped()
                    } else {
                        Stdio::inherit()
                    };

                    match Command::new(command)
                        .args(args)
                        .stdin(stdin)
                        .stdout(stdout)
                        .spawn()
                    {
                        Ok(output) => {
                            previous_command = Some(output);
                        }

                        Err(e) => {
                            previous_command = None;
                            eprintln!("{}: {}", command, e);
                        }
                    }
                }
            }
        }

        if let Some(mut final_command) = previous_command {
            if let Err(e) = final_command.wait() {
                eprintln!("Process wait failed: {}", e);
            }
        }
    }
}
