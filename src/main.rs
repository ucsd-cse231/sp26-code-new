use std::env;
use std::fs::File;
use std::io::prelude::*;
use sexp::Atom::*;
use sexp::*;

enum Expr {
    Num(i32),
    Add1(Box<Expr>),
    Sub1(Box<Expr>),
}

fn num(n:i32) -> Expr {
    Expr::Num(n)
}

fn add1(e:Expr) -> Expr {
    Expr::Add1(Box::new(e))
}

fn sub1(e:Expr) -> Expr {
    Expr::Sub1(Box::new(e))
}

fn eval(e: &Expr) -> i32 {
    match e {
        Expr::Num(n) => *n,
        Expr::Add1(e) => eval(e) + 1,
        Expr::Sub1(e) => eval(e) - 1,
    }
}

// "42"                 ---> Expr::Num(42)
// "(add1 42)"          ---> Expr::Add1(Box::new(Expr::Num(42)))
// "(sub1 (add1 42))"   ---> Expr::Sub1(Box::new(Expr::Add1(Box::new(Expr::Num(42)))))


pub fn parse_expr(s: &Sexp) -> Expr {
    match s {
        Sexp::Atom(I(n)) => num(i32::try_from(*n).unwrap()),
        Sexp::List(vec) => match &vec[..] {
            [Sexp::Atom(S(op)), e] if op == "add1" => add1(parse_expr(e)),
            [Sexp::Atom(S(op)), e] if op == "sub1" => sub1(parse_expr(e)),
            _ => panic!("parse error (1) {}", s),
        },
        _ => panic!("parse error (2) {}", s),
    }
}

fn compile_expr(e: &Expr) -> String {
    match e {
        Expr::Num(n) => format!("mov rax, {}", *n),
        Expr::Add1(e1) => {
            let e1_code = compile_expr(e1);
            format!(
                "{e1_code}\n\
                 add rax, 1",
            )
        }
        Expr::Sub1(e1) => {
            let e1_code = compile_expr(e1);
            format!(
                "{e1_code}\n\
                 sub rax, 1",
            )
        }
    }
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();

    let in_name = &args[1];
    let out_name = &args[2];

    let mut in_file = File::open(in_name)?;
    let mut in_contents = String::new();
    in_file.read_to_string(&mut in_contents)?;

    let expr = parse_expr(&sexp::parse(&in_contents).unwrap());
    let code = compile_expr(&expr);

    let asm_program = format!(
        "section .text\n\
        global our_code_starts_here\n\
        our_code_starts_here:\n\
        {code}\n\
        ret"
    );

    let mut out_file = File::create(out_name)?;
    out_file.write_all(asm_program.as_bytes())?;

    Ok(())
}
