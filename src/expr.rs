use im::HashMap;
use sexp::Atom::*;
use sexp::*;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum BinOp {
    Add,
    Eq,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Expr {
    // Week 1
    Num(i32),
    Add1(Box<Expr>),
    Sub1(Box<Expr>),
    Neg(Box<Expr>),
    // Week 2 Let
    Var(String),
    Let(String, Box<Expr>, Box<Expr>),
    // Week 2 Bin
    Bin(BinOp, Box<Expr>, Box<Expr>),
    // Week 2 If
    True,
    False,
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    // Week 3 Input
    Input,
    // Week 4 set/block
    Set(String, Box<Expr>),
    Block(Vec<Expr>),
    // Week 4 loop/break
    Loop(Box<Expr>),
    Break(Box<Expr>),
}

pub fn num(n: i32) -> Expr {
    Expr::Num(n)
}

pub fn add1(e: Expr) -> Expr {
    Expr::Add1(Box::new(e))
}

pub fn sub1(e: Expr) -> Expr {
    Expr::Sub1(Box::new(e))
}

pub fn negate(e: Expr) -> Expr {
    Expr::Neg(Box::new(e))
}

pub fn loop_(e: Expr) -> Expr {
    Expr::Loop(Box::new(e))
}
pub fn break_(e: Expr) -> Expr {
    Expr::Break(Box::new(e))
}

pub fn add(e1: Expr, e2: Expr) -> Expr {
    Expr::Bin(BinOp::Add, Box::new(e1), Box::new(e2))
}

pub fn eq(e1: Expr, e2: Expr) -> Expr {
    Expr::Bin(BinOp::Eq, Box::new(e1), Box::new(e2))
}

pub fn ite(e1: Expr, e2: Expr, e3: Expr) -> Expr {
    Expr::If(Box::new(e1), Box::new(e2), Box::new(e3))
}

pub fn expr0() -> Expr {
    add1(sub1(num(5)))
}

fn input_var() -> String {
    "#input".to_string()
}

fn parse_bind(s: &Sexp) -> (String, Expr) {
    match s {
        Sexp::List(vec) => match &vec[..] {
            [Sexp::Atom(S(x)), e] => (x.to_string(), parse_expr(e)),
            _ => panic!("parse error"),
        },
        _ => panic!("parse error"),
    }
}

pub fn parse(s: &str) -> Expr {
    parse_expr(&sexp::parse(s).unwrap())
}

pub fn parse_expr(s: &Sexp) -> Expr {
    match s {
        Sexp::Atom(I(n)) => num(i32::try_from(*n).unwrap()),
        Sexp::Atom(S(s)) if s == "true" => Expr::True,
        Sexp::Atom(S(s)) if s == "false" => Expr::False,
        Sexp::Atom(S(s)) if s == "input" => Expr::Input,
        Sexp::Atom(S(s)) => Expr::Var(s.clone()),
        Sexp::List(vec) => match &vec[..] {
            [Sexp::Atom(S(op)), e] if op == "add1" => add1(parse_expr(e)),
            [Sexp::Atom(S(op)), e] if op == "sub1" => sub1(parse_expr(e)),
            [Sexp::Atom(S(op)), e] if op == "negate" => negate(parse_expr(e)),
            [Sexp::Atom(S(op)), bind, e2] if op == "let" => {
                let (x, e1) = parse_bind(bind);
                let e2 = parse_expr(e2);
                Expr::Let(x, Box::new(e1), Box::new(e2))
            }
            [Sexp::Atom(S(op)), e1, e2] if op == "+" => add(parse_expr(e1), parse_expr(e2)),
            [Sexp::Atom(S(op)), e1, e2] if op == "=" => eq(parse_expr(e1), parse_expr(e2)),
            [Sexp::Atom(S(op)), e1, e2, e3] if op == "if" => {
                ite(parse_expr(e1), parse_expr(e2), parse_expr(e3))
            }
            [Sexp::Atom(S(op)), Sexp::Atom(S(x)), e] if op == "set!" => {
                Expr::Set(x.to_string(), Box::new(parse_expr(e)))
            }
            [Sexp::Atom(S(op)), exprs @ ..] if op == "block" => {
                Expr::Block(exprs.into_iter().map(parse_expr).collect())
            }
            [Sexp::Atom(S(op)), e] if op == "loop" => loop_(parse_expr(e)),
            [Sexp::Atom(S(op)), e] if op == "break" => break_(parse_expr(e)),
            _ => panic!("parse error (1) {}", s),
        },
        _ => panic!("parse error (2) {}", s),
    }
}

pub fn eval_bool(b: bool) -> i32 {
    if b { 1 } else { 0 }
}

pub fn eval_input(s: &str, input: i32) -> i32 {
    let e = parse(s);
    let mut env = HashMap::new();
    env = env.update(input_var(), input);
    println!("TRACE: eval = {e:?}, env = {env:?}");
    eval(&e, &mut env).unwrap()
}

/*
enum Result<T, E> {
    Ok(T),
    Err(E)
}
*/

pub fn eval(e: &Expr, env: &mut HashMap<String, i32>) -> Result<i32, i32> {
    match e {
        Expr::Loop(expr) => match eval(expr, env) {
            Ok(_) => eval(e, env),
            Err(val) => Ok(val),
        },

        Expr::Break(e) => match eval(e, env) {
            Ok(val) => Err(val),
            Err(val) => Err(val),
        },

        Expr::Set(x, e) => {
            let v = eval(e, env)?;
            *env = env.update(x.to_string(), v);
            Ok(v)
        }
        Expr::Block(es) => {
            let mut val = 0;
            for e in es {
                val = eval(e, env)?;
            }
            Ok(val)
        }
        Expr::Num(n) => Ok(*n),
        Expr::Add1(e1) => Ok(eval(e1, env)? + 1),
        Expr::Sub1(e1) => Ok(eval(e1, env)? - 1),
        Expr::Neg(e1) => Ok(-eval(e1, env)?),
        Expr::Var(x) => match env.get(x) {
            Some(v) => Ok(*v),
            None => panic!("YIKES: unvboyund variable {x}"),
        },
        Expr::Let(x, e1, e2) => {
            let v1 = eval(e1, env)?;
            let mut new_env = env.update(x.to_string(), v1);
            eval(e2, &mut new_env)
        }
        Expr::Bin(BinOp::Add, e1, e2) => Ok(eval(e1, env)? + eval(e2, env)?),

        Expr::Bin(BinOp::Eq, e1, e2) => Ok(eval_bool(eval(e1, env)? == eval(e2, env)?)),
        Expr::True => Ok(eval_bool(true)),
        Expr::False => Ok(eval_bool(false)),
        Expr::If(cond, e1, e2) => {
            if eval(cond, env)? != 0 {
                eval(e1, env)
            } else {
                eval(e2, env)
            }
        }
        Expr::Input => Ok(*env.get(&input_var()).unwrap()),
    }
}

#[cfg(test)]
mod tests {
    use std::{fs::File, io::Read};

    use super::*;

    fn run_file(file: &str, input: i32) -> i32 {
        let mut in_file = File::open(file).unwrap();
        let mut in_contents = String::new();
        in_file.read_to_string(&mut in_contents).unwrap();
        run(&in_contents, input)
    }

    fn run(s: &str, input: i32) -> i32 {
        eval_input(s, input)
    }

    #[test]
    fn test_set3() {
        assert_eq!(run_file("test/set3.snek", 0), 100);
    }
}
