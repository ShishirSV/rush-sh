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

        let request = parse_input(input);
        if request.len() == 0 {
            continue;
        }

        shell.run_command(&request, &built_ins);
    }
}
