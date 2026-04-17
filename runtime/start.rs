use std::env;
#[link(name = "our_code")]
extern "C" {
    // The \x01 here is an undocumented feature of LLVM (which Rust uses) that ensures
    // it does not add an underscore in front of the name, which happens on OSX
    // Courtesy of Max New
    // (https://maxsnew.com/teaching/eecs-483-fa22/hw_adder_assignment.html)
    #[link_name = "\x01our_code_starts_here"]
    fn our_code_starts_here(input: i64) -> i64;
}

#[export_name = "\x01snek_error"]
fn snek_error(code: i64) {
    println!("OH NO! Runtime error {code}");
    std::process::exit(1)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let input = parse_input(&args);
    let i: i64 = unsafe { our_code_starts_here(input) };
    print_snek(i)
}

fn print_snek(i: i64) {
    if i == 3 {
        println!("true")
    } else if i == 1 {
        println!("false")
    } else {
        println!("{}", i >> 1)
    }
}

fn parse_input(v: &Vec<String>) -> i64 {
    if v.len() <= 1 {
        return 0;
    }
    let s = &v[1];
    if s == "true" {
        3
    } else if s == "false" {
        1
    } else {
        s.parse::<i64>().unwrap() << 1
    }
}
