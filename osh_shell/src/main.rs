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

        let c_args: Vec<_> = parts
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