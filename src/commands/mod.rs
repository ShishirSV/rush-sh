mod cd;
mod exit;
mod which;

use std::collections::HashMap;

use crate::shell::Shell;

pub trait Builtin {
    fn run(
        &self,
        shell: &mut Shell,
        args: &[String],
        builtins: &HashMap<String, Box<dyn Builtin>>,
    ) -> i32;
}

pub fn get_builtins() -> HashMap<String, Box<dyn Builtin>> {
    let mut map: HashMap<String, Box<dyn Builtin>> = HashMap::new();

    map.insert("cd".to_string(), Box::new(cd::Cd));
    map.insert("exit".to_string(), Box::new(exit::Exit));
    map.insert("which".to_string(), Box::new(which::Which));

    map
}
