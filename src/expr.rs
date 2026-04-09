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
            _ => panic!("parse error (1) {}", s),
        },
        _ => panic!("parse error (2) {}", s),
    }
}

pub fn eval_bool(b: bool) -> i32 {
    if b { 1 } else { 0 }
}

pub fn eval(e: &Expr, env: &HashMap<String, i32>) -> i32 {
    match e {
        Expr::Num(n) => *n,
        Expr::Add1(e1) => eval(e1, env) + 1,
        Expr::Sub1(e1) => eval(e1, env) - 1,
        Expr::Neg(e1) => -eval(e1, env),
        Expr::Var(x) => *env.get(x).unwrap(),
        Expr::Let(x, e1, e2) => {
            let v1 = eval(e1, env);
            let new_env = env.update(x.to_string(), v1);
            eval(e2, &new_env)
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
    }
}
