mod cd;

use std::collections::HashMap;

use crate::shell::Shell;

pub trait Builtin {
    fn run(&self, shell: &Shell, args: &[String]) -> i32;
}

pub fn get_builtins() -> HashMap<String, Box<dyn Builtin>> {
    let mut map: HashMap<String, Box<dyn Builtin>> = HashMap::new();

    map.insert("cd".to_string(), Box::new(cd::Cd));

    map
}
