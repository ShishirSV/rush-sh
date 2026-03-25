use crate::commands::Builtin;
use crate::parser::CommandRequest;
use std::collections::HashMap;
use std::process::{Command, Stdio};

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
        req: &Vec<CommandRequest>,
        built_ins: &HashMap<String, Box<dyn Builtin>>,
    ) {
        if req.is_empty() {
            return;
        }

        if req.len() == 1 {
            let command = &req[0];
            if let Some(built_in) = built_ins.get(&command.binary) {
                self.last_exit_status = built_in.run(self, &command.args, built_ins);
                return;
            }
        }

        self.execute_pipeline(req);
    }

    fn execute_pipeline(&mut self, pipeline: &Vec<CommandRequest>) {
        let mut previous_output = None;
        let mut children = Vec::new();

        for (i, req) in pipeline.iter().enumerate() {
            let is_last = i == pipeline.len() - 1;

            let mut command = Command::new(&req.binary);
            command.args(&req.args);

            // Using input from previous command
            if let Some(output) = previous_output.take() {
                command.stdin(output);
            }

            // Output to next command
            if !is_last {
                command.stdout(Stdio::piped());
            }

            match command.spawn() {
                Ok(mut child) => {
                    if !is_last {
                        previous_output = child.stdout.take().map(Stdio::from);
                    }
                    children.push(child);
                }
                Err(_e) => {
                    eprintln!("Command not found: {}", req.binary);
                    self.last_exit_status = 1;
                    return;
                }
            }
        }

        for mut child in children {
            if let Ok(status) = child.wait() {
                self.last_exit_status = status.code().unwrap_or(0);
            }
        }
    }
}
