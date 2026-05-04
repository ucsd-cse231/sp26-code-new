#![allow(static_mut_refs)]

use std::convert::TryInto;
use std::env;
// use std::mem;

#[repr(align(16))]
struct AlignedHeap([u64; 100000]);
static mut HEAP: AlignedHeap = AlignedHeap([0; 100000]);
// static mut HEAP: [u64; 100000] = [0; 100000];

#[link(name = "our_code")]
extern "C" {
    // The \x01 here is an undocumented feature of LLVM (which Rust uses) that ensures
    // it does not add an underscore in front of the name, which happens on OSX
    // Courtesy of Max New
    // (https://maxsnew.com/teaching/eecs-483-fa22/hw_adder_assignment.html)
    #[link_name = "\x01our_code_starts_here"]
    fn our_code_starts_here(input: i64, heap: *mut u64) -> i64;
}

const TRUE: i64 = 7;
const FALSE: i64 = 3;
const NIL: i64 = 9;

fn main() {
    let args: Vec<String> = env::args().collect();
    let input = parse_input(&args);
    let i: i64 = unsafe { our_code_starts_here(input, HEAP.0.as_mut_ptr()) };
    snek_print(i);
}

fn parse_input(v: &Vec<String>) -> i64 {
    if v.len() <= 1 {
        return 0;
    }
    let s = &v[1];
    if s == "true" {
        TRUE
    } else if s == "false" {
        FALSE
    } else {
        s.parse::<i64>().unwrap() << 1
    }
}

#[export_name = "\x01snek_error"]
pub fn snek_error(errcode: i64) {
    println!("ERROR: Yikes! A run-time error occurred {errcode}.");
    std::process::exit(1);
}

fn print_val(val: i64) {
    if val == FALSE {
        print!("false");
    } else if val == TRUE {
        print!("true");
    } else if val & 1 == 0 {
        print!("{}", val >> 1);
    } else if val == NIL {
        print!("nil");
    } else {
        // let ptr: *const i64 = unsafe { mem::transmute::<i64, *const i64>(val - 1) };
        let ptr: *const i64 =
            std::ptr::with_exposed_provenance::<i64>((val - 1).try_into().unwrap());
        let val1 = unsafe { *ptr };
        let val2 = unsafe { *ptr.add(1) };
        print!("(vec ");
        print_val(val1);
        print!(" ");
        print_val(val2);
        print!(")");
    }
}

#[export_name = "\x01snek_print"]
fn snek_print(val: i64) -> i64 {
    print_val(val);
    print!("\n");
    return val;
}
