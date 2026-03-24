use std::process;

use crate::commands::Builtin;
use crate::shell::Shell;
use std::collections::HashMap;

pub struct Exit;

impl Builtin for Exit {
    fn run(
        &self,
        _shell: &mut Shell,
        args: &[String],
        _builtins: &HashMap<String, Box<dyn Builtin>>,
    ) -> i32 {
        let exit_code = args.get(0).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);

        process::exit(exit_code);
    }
}
