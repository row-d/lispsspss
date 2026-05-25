use std::collections::{HashMap, HashSet};

pub struct DeterministicFiniteAutomaton {
    states: HashSet<i64>,
    alphabet: HashSet<char>,
    transitions: HashMap<(i64, char), i64>,
    start_state: i64,
    accept_states: HashSet<i64>,
}

impl DeterministicFiniteAutomaton {
    pub fn new() -> Self {
        DeterministicFiniteAutomaton {
            states: HashSet::new(),
            alphabet: HashSet::new(),
            transitions: HashMap::new(),
            start_state: 0,
            accept_states: HashSet::new(),
        }
    }

    pub fn add_state(&mut self, state: i64) {
        self.states.insert(state);
    }

    pub fn add_alphabet(&mut self, symbol: char) {
        self.alphabet.insert(symbol);
    }

    pub fn add_transition(&mut self, from: i64, to: i64, symbol: char) {
        self.transitions.insert((from, symbol), to);
    }

    pub fn set_start_state(&mut self, state: i64) {
        self.start_state = state;
    }

    pub fn add_accept_state(&mut self, state: i64) {
        self.accept_states.insert(state);
    }

    pub fn is_accepted(&self, input: String) -> bool {
        let mut current_state = self.start_state;
        for symbol in input.chars() {
            if !self.alphabet.contains(&symbol) {
                return false;
            }
            if let Some(&next_state) = self.transitions.get(&(current_state, symbol)) {
                current_state = next_state;
            } else {
                return false;
            }
        }
        self.accept_states.contains(&current_state)
    }
}
