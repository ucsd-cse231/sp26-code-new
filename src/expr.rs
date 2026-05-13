use im::HashMap;
use sexp::Atom::*;
use sexp::*;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum BinOp {
    Add,
    Mul,
    Eq,
    Le,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Defn {
    pub name: String,
    pub params: Vec<String>,
    pub body: Expr,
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
    // Week 2 Tag
    Input,
    // Week 3 set/block
    Set(String, Box<Expr>),
    Block(Vec<Expr>),
    // Week 3 loop/break
    Loop(Box<Expr>),
    Break(Box<Expr>),
    // Week 4 Print
    Print(Box<Expr>),
    // Week 4 Fun
    Call1(String, Box<Expr>),
    Call2(String, Box<Expr>, Box<Expr>),
    // Week 6 Heap
    Nil,
    Vec(Box<Expr>, Box<Expr>),
    Get(Box<Expr>, Index),
    // Week 7
    Fun(Box<Defn>),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Index {
    Zero,
    One,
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
pub fn print_(e: Expr) -> Expr {
    Expr::Print(Box::new(e))
}

pub fn vec_(e1: Expr, e2: Expr) -> Expr {
    Expr::Vec(Box::new(e1), Box::new(e2))
}

pub fn get(e: Expr, i: Index) -> Expr {
    Expr::Get(Box::new(e), i)
}

pub fn add(e1: Expr, e2: Expr) -> Expr {
    Expr::Bin(BinOp::Add, Box::new(e1), Box::new(e2))
}

pub fn mul(e1: Expr, e2: Expr) -> Expr {
    Expr::Bin(BinOp::Mul, Box::new(e1), Box::new(e2))
}

pub fn eq(e1: Expr, e2: Expr) -> Expr {
    Expr::Bin(BinOp::Eq, Box::new(e1), Box::new(e2))
}

pub fn le(e1: Expr, e2: Expr) -> Expr {
    Expr::Bin(BinOp::Le, Box::new(e1), Box::new(e2))
}

pub fn ite(e1: Expr, e2: Expr, e3: Expr) -> Expr {
    Expr::If(Box::new(e1), Box::new(e2), Box::new(e3))
}

fn loop_(e: Expr) -> Expr {
    Expr::Loop(Box::new(e))
}

fn break_(e: Expr) -> Expr {
    Expr::Break(Box::new(e))
}

pub fn expr0() -> Expr {
    add1(sub1(num(5)))
}

pub fn input_var() -> String {
    "#input".to_string()
}

pub fn parse(s: &str) -> Expr {
    let s = format!("({})", s);
    let s = sexp::parse(&s).unwrap_or_else(|_| panic!("invalid s-expr"));
    parse_prog(&s)
}

fn parse_prog(e: &Sexp) -> Expr {
    let Sexp::List(es) = e else {
        panic!("syntax error: program must be a list")
    };
    if let [defs @ .., expr] = &es[..] {
        let defns: Vec<_> = defs.iter().map(|e| parse_defn(e)).collect();
        let mut expr = parse_expr(expr);
        for defn in defns.into_iter().rev() {
            let name = defn.name.clone();
            let defn = Box::new(Expr::Fun(Box::new(defn)));
            expr = Expr::Let(name, defn, Box::new(expr))
        }
        expr
    } else {
        panic!("syntax error: program must contain a main expression")
    }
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

fn parse_ident(s: &Sexp) -> String {
    match s {
        Sexp::Atom(S(x)) => x.to_string(),
        _ => panic!("parse error"),
    }
}

pub fn parse_defn(s: &Sexp) -> Defn {
    let Sexp::List(es) = s else {
        panic!("syntax error: expected a list")
    };
    match &es[..] {
        [Sexp::Atom(S(op)), Sexp::List(es), body] if op == "fun" => {
            let [name, params @ ..] = &es[..] else {
                panic!("missing function name");
            };
            if params.len() >= 1 {
                Defn {
                    name: parse_ident(name),
                    params: params.iter().map(|p| parse_ident(p)).collect(),
                    body: parse_expr(body),
                }
            } else {
                panic!("syntax error: expected a list of 3 elements")
            }
        }

        _ => panic!("syntax error: expected a list of 4 elements"),
    }
}

fn parse_index(s: &Sexp) -> Index {
    match s {
        Sexp::Atom(I(0)) => Index::Zero,
        Sexp::Atom(I(1)) => Index::One,
        _ => panic!("parse error: {s}"),
    }
}

fn parse_expr(s: &Sexp) -> Expr {
    match s {
        Sexp::Atom(I(n)) => num(i32::try_from(*n).unwrap()),
        Sexp::Atom(S(s)) if s == "true" => Expr::True,
        Sexp::Atom(S(s)) if s == "false" => Expr::False,
        Sexp::Atom(S(s)) if s == "input" => Expr::Input,
        Sexp::Atom(S(s)) if s == "nil" => Expr::Nil,
        Sexp::Atom(S(s)) => Expr::Var(s.clone()),
        Sexp::List(vec) => match &vec[..] {
            [Sexp::Atom(S(op)), ..] if op == "fun" => Expr::Fun(Box::new(parse_defn(s))),
            [Sexp::Atom(S(op)), e] if op == "add1" => add1(parse_expr(e)),
            [Sexp::Atom(S(op)), e] if op == "sub1" => sub1(parse_expr(e)),
            [Sexp::Atom(S(op)), e] if op == "negate" => negate(parse_expr(e)),
            [Sexp::Atom(S(op)), e] if op == "print" => print_(parse_expr(e)),
            [Sexp::Atom(S(op)), bind, e2] if op == "let" => {
                let (x, e1) = parse_bind(bind);
                let e2 = parse_expr(e2);
                Expr::Let(x, Box::new(e1), Box::new(e2))
            }
            [Sexp::Atom(S(op)), e1, e2] if op == "vec" => vec_(parse_expr(e1), parse_expr(e2)),
            [Sexp::Atom(S(op)), e1, e2] if op == "vec-get" => get(parse_expr(e1), parse_index(e2)),
            [Sexp::Atom(S(op)), e1, e2] if op == "+" => add(parse_expr(e1), parse_expr(e2)),
            [Sexp::Atom(S(op)), e1, e2] if op == "*" => mul(parse_expr(e1), parse_expr(e2)),
            [Sexp::Atom(S(op)), e1, e2] if op == "=" => eq(parse_expr(e1), parse_expr(e2)),
            [Sexp::Atom(S(op)), e1, e2] if op == "<=" => le(parse_expr(e1), parse_expr(e2)),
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
            [Sexp::Atom(S(f)), e1] => Expr::Call1(f.to_string(), Box::new(parse_expr(e1))),
            [Sexp::Atom(S(f)), e1, e2] => Expr::Call2(
                f.to_string(),
                Box::new(parse_expr(e1)),
                Box::new(parse_expr(e2)),
            ),
            _ => panic!("parse error (1) {}", s),
        },
        _ => panic!("parse error (2) {}", s),
    }
}

pub fn eval_bool(b: bool) -> i32 {
    if b { 1 } else { 0 }
}

pub fn eval_input(s: &str, input: Val) -> Result<Val, ()> {
    let prog = parse(s);
    let mut env: Env = HashMap::new();
    env = env.update(input_var(), input);
    match eval(&prog, &mut env) {
        Ok(v) | Err(Err::Break(v)) => Ok(v),
        Err(_) => Err(()),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Val {
    Num(i32),
    Bool(bool),
    MyVec(Vec<Val>),
    Fun(Defn),
}

type Env = HashMap<String, Val>;
type FunEnv = std::collections::HashMap<String, Defn>;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Err {
    Break(Val),
    UnboundVar(String),
    TypeError(String),
}

fn eval_add1(v: Val) -> Result<Val, Err> {
    match v {
        Val::Num(n) => Ok(Val::Num(n + 1)),
        _ => Err(Err::TypeError(format!("add1 expected number, got {:?}", v))),
    }
}

fn eval_sub1(v: Val) -> Result<Val, Err> {
    match v {
        Val::Num(n) => Ok(Val::Num(n - 1)),
        _ => Err(Err::TypeError(format!("sub1 expected number, got {:?}", v))),
    }
}

fn eval_neg(v: Val) -> Result<Val, Err> {
    match v {
        Val::Num(n) => Ok(Val::Num(-n)),
        _ => Err(Err::TypeError(format!(
            "negate expected number, got {:?}",
            v
        ))),
    }
}

fn eval_var(x: &String, env: &Env) -> Result<Val, Err> {
    match env.get(x) {
        Some(v) => Ok(v.clone()),
        None => Err(Err::UnboundVar(x.clone())),
    }
}

fn eval_bin(op: &BinOp, v1: Val, v2: Val) -> Result<Val, Err> {
    match (op, v1, v2) {
        (BinOp::Eq, v1, v2) => Ok(Val::Bool(v1 == v2)),
        (BinOp::Le, v1, v2) => Ok(Val::Bool(v1 <= v2)),
        (BinOp::Add, Val::Num(n1), Val::Num(n2)) => Ok(Val::Num(n1 + n2)),
        (BinOp::Mul, Val::Num(n1), Val::Num(n2)) => Ok(Val::Num(n1 * n2)),
        (_, v1, v2) => Err(Err::TypeError(format!(
            "arith op expected numbers, got {:?} and {:?}",
            v1, v2
        ))),
    }
}

pub fn eval(e: &Expr, env: &mut Env) -> Result<Val, Err> {
    match e {
        Expr::Num(n) => Ok(Val::Num(*n)),
        Expr::Add1(e1) => eval_add1(eval(e1, env)?),
        Expr::Sub1(e1) => eval_sub1(eval(e1, env)?),
        Expr::Neg(e1) => eval_neg(eval(e1, env)?),
        Expr::Var(x) => eval_var(x, env),
        Expr::Let(x, e1, e2) => {
            let v1 = eval(e1, env)?;
            let mut new_env = env.update(x.to_string(), v1);
            eval(e2, &mut new_env)
        }
        Expr::Bin(op, e1, e2) => {
            let v1 = eval(e1, env)?;
            let v2 = eval(e2, env)?;
            eval_bin(op, v1, v2)
        }
        Expr::True => Ok(Val::Bool(true)),
        Expr::False => Ok(Val::Bool(false)),
        Expr::If(cond, e1, e2) => match eval(cond, env)? {
            Val::Bool(b) => {
                if b {
                    eval(e1, env)
                } else {
                    eval(e2, env)
                }
            }
            v => Err(Err::TypeError(format!(
                "if condition expected boolean, got {:?}",
                v
            ))),
        },
        Expr::Input => Ok(env.get(&input_var()).cloned().unwrap_or(Val::Num(0))),
        Expr::Set(x, e) => {
            let v = eval(e, env)?;
            *env = env.update(x.to_string(), v.clone());
            Ok(v)
        }
        Expr::Block(es) => {
            let mut val = Val::Num(0);
            for e in es {
                val = eval(e, env)?;
            }
            Ok(val)
        }
        Expr::Loop(body) => {
            let body_res = eval(body, env);
            match body_res {
                Ok(_) => eval(e, env),
                Err(Err::Break(v)) => Ok(v),
                Err(e) => Err(e),
            }
        }
        Expr::Break(e) => Err(Err::Break(eval(e, env)?)),
        Expr::Print(e) => {
            let v = eval(e, env)?;
            println!("{v:?}");
            Ok(v)
        }
        Expr::Call1(f, e1) => {
            let v1 = eval(e1, env)?;
            let f_def = match eval_var(f, env)? {
                Val::Fun(defn) => defn,
                _ => panic!("OH GOD, Not A fUNCTION!!!"),
            };
            let mut f_env = Env::new().update(f_def.params[0].clone(), v1);
            eval(&f_def.body, &mut f_env)
        }
        Expr::Call2(f, e1, e2) => {
            let v1 = eval(e1, env)?;
            let v2 = eval(e2, env)?;

            let f_def = match eval_var(f, env)? {
                Val::Fun(defn) => defn,
                _ => panic!("OH GOD, Not A fUNCTION!!!"),
            };
            let mut f_env = Env::new()
                .update(f_def.params[0].clone(), v1)
                .update(f_def.params[1].clone(), v2);
            eval(&f_def.body, &mut f_env)
        }
        Expr::Nil => Ok(Val::MyVec(vec![])),
        Expr::Vec(e1, e2) => {
            let v1 = eval(e1, env)?;
            let v2 = eval(e2, env)?;
            Ok(Val::MyVec(vec![v1, v2]))
        }
        Expr::Get(expr, index) => {
            let v = eval(expr, env)?;
            match v {
                Val::MyVec(vs) => {
                    let i = match index {
                        Index::Zero => 0,
                        Index::One => 1,
                    };
                    Ok(vs[i].clone())
                }
                _ => Err(Err::TypeError(format!(
                    "invalid index {index:?} for value {v:?}"
                ))),
            }
        }
        Expr::Fun(defn) => Ok(Val::Fun(*defn.clone())),
    }
}

#[cfg(test)]
mod tests {
    use std::{fs::File, io::Read};

    use super::*;

    fn run_file(file: &str, input: i32) -> Result<Val, ()> {
        let mut in_file = File::open(file).unwrap();
        let mut in_contents = String::new();
        in_file.read_to_string(&mut in_contents).unwrap();
        run(&in_contents, input)
    }

    fn run(s: &str, input: i32) -> Result<Val, ()> {
        eval_input(s, Val::Num(input))
    }

    #[test]
    fn test_set_basic() {
        assert_eq!(run_file("test/set0.snek", 0), Ok(Val::Num(10)));
    }

    #[test]
    fn test_set_updates_variable() {
        assert_eq!(run_file("test/set1.snek", 0), Ok(Val::Num(105)));
    }

    #[test]
    fn test_set_does_not_leak_scope() {
        assert_eq!(run_file("test/set2.snek", 0), Ok(Val::Num(1)));
    }

    #[test]
    fn test_block_returns_last() {
        assert_eq!(run_file("test/block0.snek", 0), Ok(Val::Num(3)));
    }

    #[test]
    fn test_block_with_set() {
        assert_eq!(run_file("test/block1.snek", 0), Ok(Val::Num(2)));
    }

    #[test]
    fn test_block_nested() {
        assert_eq!(run_file("test/block2.snek", 0), Ok(Val::Num(6)));
    }

    #[test]
    fn test_loop_sum() {
        let res = run_file("test/loop0_sum.snek", 6);
        assert_eq!(res, Ok(Val::Num(15)));
    }

    #[test]
    fn test_loop_fac() {
        let res = run_file("test/loop1_fac.snek", 6);
        assert_eq!(res, Ok(Val::Num(120)));
    }

    #[test]
    fn test_fun0() {
        let res = run_file("test/fun0.snek", 100);
        assert_eq!(res, Ok(Val::Num(101)));
    }

    #[test]
    fn test_fun1() {
        let res = run_file("test/fun1.snek", 0);
        assert_eq!(res, Ok(Val::Num(120)));
    }

    #[test]
    fn test_fun2() {
        let res = run_file("test/fun2.snek", 0);
        assert_eq!(res, Ok(Val::Num(55)));
    }
}
