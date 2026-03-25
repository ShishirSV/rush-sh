use crate::commands::Builtin;
use crate::shell::Shell;
use std::collections::HashMap;
use std::env;

pub struct Which;

impl Builtin for Which {
    fn run(
        &self,
        _shell: &mut Shell,
        args: &[String],
        builtins: &HashMap<String, Box<dyn Builtin>>,
    ) -> i32 {
        if args.is_empty() {
            eprintln!("which: missing arguments");
            return 1;
        }

        let arg = args.get(0).unwrap();
        if builtins.contains_key(arg) {
            println!("{}: Built in command", arg);
            return 0;
        }

        if let Ok(path_var) = env::var("PATH") {
            for path in env::split_paths(&path_var) {
                let full_path = path.join(arg);
                if full_path.exists() && full_path.is_file() {
                    println!("{}", full_path.display());
                    return 0;
                }
            }
        }

        eprintln!("{} not found", arg);
        1
    }
}
