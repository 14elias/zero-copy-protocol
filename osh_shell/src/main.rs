use nix::sys::wait::waitpid;
use nix::unistd::{execvp, fork, ForkResult};
use std::ffi::CString;
use std::io::{self, Write};
use std::process;


fn main() {
    let stdin = io::stdin();
    let mut input = String::new();

    loop {
        print!("osh>");
        io::stdout().flush().expect("Failed to flush stdout");

        input.clear();
        let read_binary = stdin.read_line(&mut input).expect("failed to read line");

        if read_binary == 0 {
            println!();
            break;
        }

        let parts: Vec<&str> = input.split_whitespace().collect();

        if parts.is_empty(){
            continue;
        }

        if parts[0] == "exit" {
            break;
        }

        let redirect_pos = parts.iter().position(|part| *part == ">");
        let(command_parts, output_file) = if let Some(pos) = redirect_pos {
            if pos + 2 != parts.len(){
                eprintln!("osh: expected exactly one filename after >");
                continue;
            }
            (&parts[..pos], Some(parts[pos + 1]))
        } else {
            (&parts[..], None)
        };

        if command_parts.is_empty() {
            eprintln!("osh: missing command");
            continue;
        }

        let c_args: Vec<_> = command_parts
            .iter()
            .map(|&arg| CString::new(arg).expect("CString::new failed"))
            .collect();

        match unsafe{ fork() } {
            Ok(ForkResult::Parent{ child }) => {
                if let Err(err) = waitpid(child, None) {
                    eprintln!("osh: waitpid failed: {}", err);
                }
            }

            Ok(ForkResult::Child) => {
                if let Some(path) = output_file {
                    match std::fs::File::create(path) {
                        Ok(file) => {
                            if let Err(err) = nix::unistd::dup2_stdout(&file) {
                                eprintln!("osh: failed to redirect stdout: {}", err);
                                process::exit(1);
                            }
                        }
                        Err(err) => {
                            eprintln!("osh: cannot open {}: {}", path, err);
                            process::exit(1);
                        }
                    }
                }
                let _  = execvp(&c_args[0], &c_args);
                eprintln!("osh: command not found: {}", parts[0]);
                process::exit(1);
            }

            Err(err) => {
                eprintln!("osh: fork failed: {}", err)
            }
        }
    }
}