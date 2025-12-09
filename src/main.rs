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
    let mut line: Vec<String> = line.split(c).map(|s| s.to_string()).collect();
    if !line.is_empty() {
	line.retain(|s| !s.is_empty());
    }
    for i in 0..line.len(){
	if line[i].contains(';'){
	    line.truncate(i);
	    break;
	}
    }
    line
}


pub fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>> // reads a file line-by-line
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}


pub fn matches(rule: Vec<String>, head: char) -> bool{
    if rule[1].len() != 1{
	return false;
    }
    let rule_bytes = rule[1].as_bytes()[0];
    let rule_char = rule_bytes as char;
    if rule_char == '*' || rule_char == head{
	return true;
    }
    return false;
}

pub fn get_char(rule: String) -> char{
    /*
    if rule.len() != 1{
	return None;
    }
    */
    let rule_bytes = rule.as_bytes()[0];
    let rule_char = rule_bytes as char;
    return rule_char;
}


pub fn string_from_tape(tape: Vec<char>) -> String{
    let mut tape_start: usize = 0;
    let mut result: String = "".to_string();
    for i in 0..tape.len() {
	if tape[i] != '_'{
	    tape_start = i;
	    break;
	}
    }
    // now, we are in the string
    for i in tape_start..tape.len(){
	if tape[i] == '_'{
	    break;
	}
	result.push(tape[i]);
    }
    return result;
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
    let mut rulesMap: HashMap<String, Vec<Vec<String>>> = HashMap::new();
    for rule in rules{
	if rule.is_empty(){
	    continue;
	}
	let state = rule[0].clone();
	rulesMap.entry(state).or_insert_with(Vec::new).push(rule);
    }
    // println!("{:?}", rulesMap.get("q").unwrap()[0][1]);

    let tape_len = tape.len();
    
    let mut tape_arr: Vec<char> = vec!['_'; tape_len*10];

    let mut tape_head = tape_len;

    for (i, c) in tape.chars().enumerate() {
        tape_arr[tape_head + i] = c;
    }

    // println!("{:?}", tape_arr[tape_head]);

    // tape, transitions initialized


    let mut state: String = "0".to_string();
    let mut halt: bool = false;
    while !halt{

	if let Some(current_rules) = rulesMap.get(&state){
	    let mut accepted_rule: Vec<String> = vec![];
	    for rule in current_rules {
		// println!("{:?}", matches(rule.to_vec(), '0'));
		if matches(rule.to_vec(), tape_arr[tape_head]){
		    // if *, continue if not, break
		    // add rule to current_rule
		    // if *, this has the chance to be overwritten
		    accepted_rule = rule.to_vec();
		    if rule[1] != "*"{
			// accept this rule
			break;
		    }
		}
	    }
	    // check for empty vec
	    if accepted_rule.len() == 0{
		let result = string_from_tape(tape_arr.clone());
		println!("Result: {}", result);
		println!("No rules found for state {}, value '{}'", state, tape_arr[tape_head]);
	    }
	    println!("Rule selected: {:?}", accepted_rule);
	    // now, we should have a rule
	    // follow directions, update state
	    if accepted_rule[2] != "*"{
		// must replace char
		tape_arr[tape_head] = get_char(accepted_rule[2].clone());
	    }
	    match accepted_rule[3].to_lowercase().as_str(){
		"l" => tape_head -= 1,
		"r" => tape_head += 1,
		"*" => {},
		_ => println!("Syntax error on rule {:?}", accepted_rule),
	    }
	    state = accepted_rule[4].clone();
	    println!("New state: {}", state);
	    if state.to_lowercase().contains("halt"){
		halt = true;
	    }
	    
	    
	}
	else {
	    println!("No rules found for state {}", state);
	}
    }
    let result = string_from_tape(tape_arr.clone());
    println!("Result: {}", result);
    
    
    
}
