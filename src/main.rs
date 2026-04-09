use std::env;
use std::fs::File;
use std::io::prelude::*;

use expr::Expr;
use im::HashMap;

use crate::expr::BinOp;

pub mod expr;

struct Stack {
    size: usize,
    map: HashMap<String, usize>,
}

impl Stack {
    pub fn new() -> Self {
        Stack {
            size: 0,
            map: HashMap::new(),
        }
    }

    fn push(&self, x: String) -> (usize, Stack) {
        let size = self.size + 1;
        let map = self.map.update(x, size);
        (size, Self { size, map })
    }

    fn get(&self, x: &String) -> Option<usize> {
        self.map.get(x).copied()
    }
}

fn compile_expr(e: &Expr, stack: &Stack) -> String {
    match e {
        Expr::Num(n) => format!("mov rax, {}", *n),
        Expr::Add1(e1) => {
            let e1_code = compile_expr(e1, stack);
            format!(
                "{e1_code}\n\
                 add rax, 1",
            )
        }
        Expr::Sub1(e1) => {
            let e1_code = compile_expr(e1, stack);
            format!(
                "{e1_code}\n\
                 sub rax, 1",
            )
        }
        Expr::Neg(e1) => {
            let e1_code = compile_expr(e1, stack);
            format!(
                "{e1_code}\n\
                 neg rax",
            )
        }
        Expr::Var(x) => {
            let x_pos = match stack.get(x) {
                Some(x_pos) => x_pos,
                None => panic!("ERROR: unbound variable `{x}`"),
            };
            format!("mov rax, [rbp - 8*{x_pos}]",)
        }

        Expr::Let(x, e1, e2) => {
            let e1_code = compile_expr(e1, stack);
            let (x_pos, new_stack) = stack.push(x.to_string());
            let e2_code = compile_expr(e2, &new_stack);
            format!(
                "{e1_code}\n\
                 mov [rbp - 8*{x_pos}], rax\n\
                 {e2_code}",
            )

            // 1. compute e1 into RAX
            // 2. SAVE RAX at the position for x
            // 3. compute e2
        }
        Expr::Bin(BinOp::Add, e1, e2) => {
            // 1. COMPILE e1 into RAX
            let e1_code = compile_expr(e1, stack);
            // 2. SAVE RAX as tmp on stack
            let (tmp_pos, new_stack) = stack.push("#@#@#".to_string());
            let e2_code = compile_expr(e2, &new_stack);
            // 3. COMPILE e2 into RAX
            // 4. ADD RAX, tmp
            format!(
                "{e1_code}\n\
                 mov [rbp - 8*{tmp_pos}], rax\n\
                 {e2_code}\n\
                 add rax, [rbp - 8*{tmp_pos}]",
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

    let expr = expr::parse_expr(&sexp::parse(&in_contents).unwrap());
    let code = compile_expr(&expr, &Stack::new());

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

#[cfg(test)]
mod test {
    use crate::expr::eval;

    use super::*;

    // let (x 10) (add1 x)
    #[test]
    fn test_compile_expr() {
        let e = Expr::Let(
            "x".to_string(),
            Box::new(Expr::Num(10)),
            Box::new(Expr::Add1(Box::new(Expr::Var("x".to_string())))),
        );
        assert_eq!(eval(&e, &HashMap::new()), 11);
    }
}

/*

pub enum Option<T> {
    None,
    Some(T),
}

*/
