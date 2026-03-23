use crate::commands::Builtin;
use crate::shell::Shell;

pub struct Cd;

impl Builtin for Cd {
    fn run(&self, _shell: &Shell, args: &[String]) -> i32 {
        let path = args.get(0).map(|s| s.as_str()).unwrap_or("/");
        let initial = std::env::current_dir().unwrap();
        println!("Initial directory: {:?}", initial);

        if let Err(e) = std::env::set_current_dir(path) {
            eprintln!("cd: {}", e);
            return 1;
        } else {
            let fin = std::env::current_dir().unwrap();
            println!("Final directory: {:?}", fin);
        }

        0
    }
}
