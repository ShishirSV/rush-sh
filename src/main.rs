use rush_sh::{commands, parser::parse_input, shell::Shell};
use std::io::{self, Write};

fn main() {
    let mut shell = Shell::new();
    let built_ins = commands::get_builtins();

    loop {
        print!("rs> ");
        io::stdout().flush().expect("Failed to flush stdoout");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        let input = input.trim();

        if input == "exit" {
            break;
        }

        match parse_input(input) {
            Some(command) => {
                if built_ins.contains_key(&command.binary) {
                    shell.run_command(command, &built_ins);
                } else {
                    shell.execute_external(command);
                }
            }
            None => println!("Command not found"),
        }
    }
}
