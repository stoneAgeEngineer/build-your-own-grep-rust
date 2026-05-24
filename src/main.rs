use std::env;
use std::io;
use std::process;

fn match_pattern(input_line: &str, pattern: &str) -> bool {
    if pattern.chars().count() == 1 {
        input_line.contains(pattern)
    } else {
        panic!("unhandled pattern: {}", pattern)
    }
}

fn check_if_string_has_number(text : string) -> bool{
    for c in text.chars() {
        if c.is_ascii_digit() {
            return true;
        }
    }
    return false
}

fn check_string_for_w_char(text : string) -> bool{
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

fn check_string_for_postive_char(text : string , input_line : string) -> bool {

    for c in text.chars() {
        if input_line.contains(c){
            return true
        }
    }
    return false
}

fn check_string_for_negative_char(text : string , input_line : string) -> bool {
    for c in text.chars() {
        if input_line.contains(c) {
            continue
        }else{
            return true
        } 
    }
    return false
}

fn identify_if_multliple_char_classes_passed(text : string , input_line : string ) -> bool {

    let text_char : vec<char> = text.chars().collect();
    let input_line_char : vec<char> = input_line.chars().collect();


    return false
}

// usage: echo <input_text> | your_program.sh -e <pattern>
fn main() {
    // you can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("logs from your program will appear here!");

    if env::args().nth(1).unwrap() != "-e" {
        println!("expected first argument to be '-e'");
        process::exit(1);
    }

    let pattern = env::args().nth(2).unwrap();
    let mut input_line = string::new();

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
    }else if pattern.starts_with('[')  && pattern.ends_with(']') && pattern.contains('^'){
        let mut sanitized_string = string::new();
        for c in pattern.chars() {
            if c == '[' || c == ']' || c == '^' {
                continue;
            }
            sanitized_string.push(c)
        }
        if check_string_for_negative_char(sanitized_string , input_line){
            process::exit(0)
        }else {
            process::exit(1)
        }
    }else if pattern.starts_with("[") && pattern.ends_with("]") {
        //sanitizing the string by removing "["  "]"
        let mut sanitized_string = string::new();
        for c in pattern.chars() {
            if c == '[' || c == ']' {
                continue;
            }
            sanitized_string.push(c)
        }

        if check_string_for_postive_char(sanitized_string, input_line){
            process::exit(0)
        }else {
            process::exit(1)
        }
    }
    else if match_pattern(&input_line, &pattern) {
        process::exit(0);
    } else {
        process::exit(1);
    }

}


