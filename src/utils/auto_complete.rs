use std::u64;

pub struct TrieNode {
    pub is_end: bool,
    pub children: [Option<Box<TrieNode>>; 26],
    pub timestamp: u64,
}

impl TrieNode {
    pub fn new() -> Self {
        Self {
            is_end: false,
            children: Default::default(),
            timestamp: 0,
        }
    }
}

pub struct Trie {
    pub root: TrieNode,
}

impl Trie {
    pub fn new() -> Self {
        Self {
            root: TrieNode::new(),
        }
    }

    pub fn insert(&mut self, word: String, time: u64) {
        let mut temp = &mut self.root;

        for char in word.chars() {
            let index = (char as u8 - b'a') as usize;

            if temp.children[index].is_none() {
                temp.children[index] = Some(Box::new(TrieNode::new()));
            }

            temp = temp.children[index].as_mut().unwrap();
        }

        temp.is_end = true;
        temp.timestamp = time;
    }

    pub fn get(&self, word: String) -> Option<String> {
        let mut temp = &self.root;

        for char in word.chars() {
            let index = (char as u8 - b'a') as usize;

            if temp.children[index].is_none() {
                return None;
            }

            temp = temp.children[index].as_ref().unwrap();
        }

        let (result, _) = self.dfs(temp, &word);
        Some(result)
    }

    fn dfs(&self, curr: &TrieNode, prefix: &String) -> (String, u64) {
        let mut latest_time = u64::MIN;
        let mut latest_string = String::new();
        let mut current_string = String::from(prefix);

        if curr.is_end {
            latest_time = curr.timestamp;
            latest_string = prefix.clone();
        }

        for i in 0..26 {
            if curr.children[i].is_none() {
                continue;
            }

            let child = curr.children[i].as_ref().unwrap();
            let c = (b'a' + i as u8) as char;
            current_string.push(c);

            let (found_string, found_time) = self.dfs(child, &current_string);
            if found_time > latest_time {
                latest_time = found_time;
                latest_string = found_string;
            }
            current_string.pop();
        }

        (latest_string, latest_time)
    }
}
