use crate::commands::Builtin;
use crate::parser::CommandRequest;
use std::collections::HashMap;
use std::process::Command;

pub struct Shell {
    pub last_exit_status: i32,
}

impl Shell {
    pub fn new() -> Shell {
        Self {
            last_exit_status: 0,
        }
    }

    pub fn run_command(
        &mut self,
        req: CommandRequest,
        built_ins: &HashMap<String, Box<dyn Builtin>>,
    ) {
        let builtin_exists = built_ins.contains_key(&req.binary);

        if builtin_exists {
            let built_in = built_ins.get(&req.binary).unwrap();
            self.last_exit_status = built_in.run(self, &req.args, built_ins);
        }
    }

    pub fn execute_external(&mut self, req: CommandRequest) {
        let child = Command::new(&req.binary).args(&req.args).spawn();

        match child {
            Ok(mut child_process) => match child_process.wait() {
                Ok(status) => {
                    self.last_exit_status = status.code().unwrap_or(0);
                }
                Err(e) => eprintln!("Error waiting for process: {}", e),
            },
            Err(e) => {
                if e.kind() == std::io::ErrorKind::NotFound {
                    eprintln!("Command not found: {}", e);
                } else {
                    eprintln!("Execution error: {}", e);
                }

                self.last_exit_status = 1;
            }
        }
    }
}
