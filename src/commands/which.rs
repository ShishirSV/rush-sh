use crate::commands::Builtin;
use crate::parser::CommandRequest;
use crate::shell::Shell;
use std::collections::HashMap;

pub struct Which;

impl Builtin for Which {
    fn run(
        &self,
        shell: &mut Shell,
        args: &[String],
        builtins: &HashMap<String, Box<dyn Builtin>>,
    ) -> i32 {
        if args.len() != 1 {
            eprintln!("Not enough arguments");
            return 1;
        }

        let arg = args.get(0).unwrap();
        if builtins.contains_key(arg) {
            println!("Built in command");
        } else {
            shell.execute_external(CommandRequest {
                binary: "which".to_string(),
                args: args.to_vec(),
            });
        }

        0
    }
}
