use crate::commands::Builtin;
use crate::shell::Shell;
use std::collections::HashMap;

pub struct Cd;

impl Builtin for Cd {
    fn run(
        &self,
        _shell: &mut Shell,
        args: &[String],
        _builtins: &HashMap<String, Box<dyn Builtin>>,
    ) -> i32 {
        let path = args.get(0).map(|s| s.as_str()).unwrap_or("/");

        if let Err(e) = std::env::set_current_dir(path) {
            eprintln!("cd: {}", e);
            return 1;
        }

        0
    }
}
