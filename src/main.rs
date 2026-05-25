mod cfg;
mod lexer;
// mod tokenizer;

use lexer::dfa::DeterministicFiniteAutomaton;

use std::io::{self, Write};
// use tokenizer::tokenize;

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    let mut lang_machine = DeterministicFiniteAutomaton::new();

    lang_machine.add_state(0);
    lang_machine.add_state(1);
    lang_machine.add_alphabet('0');
    lang_machine.add_alphabet('1');
    lang_machine.set_start_state(0);
    lang_machine.add_accept_state(0);
    lang_machine.add_transition(0, 0, '1');
    lang_machine.add_transition(0, 1, '0');
    lang_machine.add_transition(1, 0, '0');
    lang_machine.add_transition(1, 1, '1');

    loop {
        print!("in> ");
        let mut input = String::new();
        stdout.flush()?;
        stdin.read_line(&mut input)?;

        // let tokens = tokenize(&input)?;
        let belongs = lang_machine.is_accepted(input.trim().to_string());
        println!("out: {}", belongs);
        // println!("out: {:?}", tokens);
    }
}
