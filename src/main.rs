use std::env;
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::io::{self, BufRead};
use std::fs::File;
use std::path::Path;
use std::collections::HashMap;


const trPath: &str = "transition_rules.txt";
const tapePath: &str = "tape.txt";



pub fn spl(line: &str, c: char) -> Vec<String>{ // splits a string into a vector of strings. Simplified functionality of string::split
    let line: Vec<String> = line.split(c).map(|s| s.to_string()).collect();
    line
}


pub fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>> // reads a file line-by-line
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}



fn main(){
    let mut tape = fs::read_to_string(tapePath)
	.expect("Could not read tape.txt");
    if tape.ends_with('\n') {
	tape.pop();
    }
    if tape.ends_with('\r') { // for Windows \r\n
	tape.pop();
    }
    let transitionRules = fs::read_to_string(trPath)
	.expect("could not read transition_rules.txt");
    // now we have the tape opened
    // we have the transitionRules in the form [current state] [current cell] [new cell] [direction] [new state]
    let mut rules: Vec<Vec<String>> = vec![];
    if let Ok(lines) = read_lines(trPath){
	for line_result in lines{
	    if let Ok(rule_line) = line_result{
		rules.push(spl(&rule_line, ' '));
	    }
	}
    }
    println!("{}", rules[0][1]);
    // let mut rulesMap = HashMap::new();
    let mut rulesMap: HashMap<String, Vec<Vec<String>>> = HashMap::new();
    for rule in rules{
	let state = rule[0].clone();
	rulesMap.entry(state).or_insert_with(Vec::new).push(rule);
    }
    // println!("{:?}", rulesMap.get("q").unwrap()[0][1]);

    let tape_len = tape.len();
    
    let mut tape_arr: Vec<char> = vec!['_'; tape_len*3];

    let mut tape_head = tape_len;

    for (i, c) in tape.chars().enumerate() {
        tape_arr[tape_head + i] = c;
    }

    println!("{:?}", tape_arr[tape_head]);

    // tape, transitions initialized
    
    
}
