use core::num;
use std::env;
use std::io;
use std::process;

fn match_pattern(input_line: &str, pattern: &str) -> bool {
    if pattern.chars().count() == 1 {
        input_line.contains(pattern)
    } else {
        panic!("Unhandled pattern: {}", pattern)
    }
}

fn check_if_string_has_number(text : String) -> bool{
    for c in text.chars() {
        if c.is_ascii_digit() {
            return true;
        }
    }
    return false
}

fn check_string_for_w_char(text : String) -> bool{
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            return true;
        }
        if c == '_'{
            return true;
        }
    }
    return false
}

// Usage: echo <input_text> | your_program.sh -E <pattern>
fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("Logs from your program will appear here!");

    if env::args().nth(1).unwrap() != "-E" {
        println!("Expected first argument to be '-E'");
        process::exit(1);
    }

    let pattern = env::args().nth(2).unwrap();
    let mut input_line = String::new();

    io::stdin().read_line(&mut input_line).unwrap();

    println!("{} pattern",pattern);
    println!("{} input line",input_line);

    if pattern == "\\d" {
        if check_if_string_has_number(input_line) {
            process::exit(0);
        } else {
            process::exit(1);
        }
    }else if pattern == "\\w" {
        if check_string_for_w_char(input_line) {
            process::exit(0);
        } else {
            process::exit(1);
        }
    }
    else if match_pattern(&input_line, &pattern) {
        process::exit(0);
    } else {
        process::exit(1);
    }

}
