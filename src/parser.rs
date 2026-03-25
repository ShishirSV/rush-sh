pub struct CommandRequest {
    pub binary: String,
    pub args: Vec<String>,
}

pub fn parse_input(input: &str) -> Vec<CommandRequest> {
    input
        .split('|')
        .filter_map(|s| {
            let mut parts = s.trim().split_whitespace();
            let binary = parts.next()?.to_string();
            let args = parts.map(|s| s.to_string()).collect();

            Some(CommandRequest { binary, args })
        })
        .collect()
}
