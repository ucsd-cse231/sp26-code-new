use im::HashMap;
use sexp::Atom::*;
use sexp::*;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum BinOp {
    Add,
    Eq,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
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
    // Week 2 Tag
    Input,
    // Week 3 set/block
    Set(String, Box<Expr>),
    Block(Vec<Expr>),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ty {
    Num,
    Bool,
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

pub fn input_var() -> String {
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

fn parse_expr(s: &Sexp) -> Expr {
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
            _ => panic!("parse error (1) {}", s),
        },
        _ => panic!("parse error (2) {}", s),
    }
}

pub fn eval_bool(b: bool) -> i32 {
    if b { 1 } else { 0 }
}

type Env = HashMap<String, i32>;

pub fn eval_input(s: &str, input: i32) -> i32 {
    let e = parse(s);
    let mut env: Env = HashMap::new();
    env = env.update(input_var(), input);
    eval(&e, &mut env)
}

pub fn eval(e: &Expr, env: &mut Env) -> i32 {
    match e {
        Expr::Num(n) => *n,
        Expr::Add1(e1) => eval(e1, env) + 1,
        Expr::Sub1(e1) => eval(e1, env) - 1,
        Expr::Neg(e1) => -eval(e1, env),
        Expr::Var(x) => *env.get(x).unwrap(),
        Expr::Let(x, e1, e2) => {
            let v1 = eval(e1, env);
            let mut new_env = env.update(x.to_string(), v1);
            eval(e2, &mut new_env)
        }
        Expr::Bin(BinOp::Add, e1, e2) => eval(e1, env) + eval(e2, env),

        Expr::Bin(BinOp::Eq, e1, e2) => eval_bool(eval(e1, env) == eval(e2, env)),
        Expr::True => eval_bool(true),
        Expr::False => eval_bool(false),
        Expr::If(cond, e1, e2) => {
            if eval(cond, env) != 0 {
                eval(e1, env)
            } else {
                eval(e2, env)
            }
        }
        Expr::Input => *env.get(&input_var()).unwrap(),
        Expr::Set(x, e) => {
            let v = eval(e, env);
            *env = env.update(x.to_string(), v);
            v
        }
        Expr::Block(es) => {
            let mut val = 0;
            for e in es {
                val = eval(e, env);
            }
            val
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{fs::File, io::Read};

    use super::*;

    fn run_file(file: &str) -> i32 {
        let mut in_file = File::open(file).unwrap();
        let mut in_contents = String::new();
        in_file.read_to_string(&mut in_contents).unwrap();
        run(&in_contents)
    }

    fn run(s: &str) -> i32 {
        eval_input(s, 0)
    }

    #[test]
    fn test_set_basic() {
        assert_eq!(run_file("test/set0.snek"), 10);
    }

    #[test]
    fn test_set_updates_variable() {
        assert_eq!(run_file("test/set1.snek"), 105);
    }

    #[test]
    fn test_set_does_not_leak_scope() {
        assert_eq!(run_file("test/set2.snek"), 1);
    }

    #[test]
    fn test_block_returns_last() {
        assert_eq!(run_file("test/block0.snek"), 3);
    }

    #[test]
    fn test_block_with_set() {
        assert_eq!(run_file("test/block1.snek"), 2);
    }

    #[test]
    fn test_block_nested() {
        assert_eq!(run_file("test/block2.snek"), 6);
    }
}
