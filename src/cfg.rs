use std::collections::{HashMap, HashSet};

struct ContextFreeGrammar {
    non_terminal: HashSet<String>,
    terminal: HashSet<String>,
    rules: HashMap<String, HashSet<String>>,
    start_symbol: String,
}

trait CFG {
    fn new() -> Self;
    fn add_non_terminal(&mut self, symbol: String);
    fn add_terminal(&mut self, symbol: String);
    fn add_rule(&mut self, from: String, to: Vec<String>);
    fn set_start_symbol(&mut self, symbol: String);
    fn is_accepted(&self, input: String) -> bool;
}

impl CFG for ContextFreeGrammar {
    fn new() -> Self {
        ContextFreeGrammar {
            non_terminal: HashSet::new(),
            terminal: HashSet::new(),
            rules: HashMap::new(),
            start_symbol: String::new(),
        }
    }

    fn add_non_terminal(&mut self, symbol: String) {
        self.non_terminal.insert(symbol);
    }

    fn add_terminal(&mut self, symbol: String) {
        self.terminal.insert(symbol);
    }

    fn add_rule(&mut self, from: String, to: Vec<String>) {
        self.rules.entry(from).or_insert(HashSet::new()).extend(to);
    }

    fn set_start_symbol(&mut self, symbol: String) {
        self.start_symbol = symbol;
    }

    fn is_accepted(&self, input: String) -> bool {
        // 
        
        false
    }
}
