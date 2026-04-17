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

#[derive(Debug)]
enum Ty {
    Num,
    Bool,
}

fn check_ty(ty: Ty, code: u32) -> String {
    let tag = match ty {
        Ty::Num => 0,
        Ty::Bool => 1,
    };
    format!(
        "mov rbx, rax\n\
        and rbx, 1\n\
        cmp rbx, {tag}\n\
        mov rcx, {code}\n\
        cmovne rdi, rcx\n\
        jne label_panic_error"
    )
}

struct Ctxt {
    counter: usize,
}

impl Ctxt {
    fn new() -> Ctxt {
        Self { counter: 0 }
    }

    fn fresh_label(&mut self) -> usize {
        let n = self.counter;
        self.counter = n + 1;
        n
    }

    fn compile_expr(&mut self, e: &Expr, stack: &Stack) -> String {
        match e {
            Expr::Num(n) => format!("mov rax, {}", *n << 1),
            Expr::Add1(e1) => {
                let e1_code = self.compile_expr(e1, stack);
                format!(
                    "{e1_code}\n\
                     add rax, 2",
                )
            }
            Expr::Sub1(e1) => {
                let e1_code = self.compile_expr(e1, stack);
                format!(
                    "{e1_code}\n\
                    sub rax, 2",
                )
            }
            Expr::Neg(e1) => {
                let e1_code = self.compile_expr(e1, stack);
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
                let e1_code = self.compile_expr(e1, stack);
                let (x_pos, new_stack) = stack.push(x.to_string());
                let e2_code = self.compile_expr(e2, &new_stack);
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
                let e1_code = self.compile_expr(e1, stack);
                let e1_check = check_ty(Ty::Num, 33);
                // 2. SAVE RAX as tmp on stack
                let (tmp_pos, new_stack) = stack.push("#@#@#".to_string());
                let e2_code = self.compile_expr(e2, &new_stack);
                let e2_check = check_ty(Ty::Num, 44);
                // 3. COMPILE e2 into RAX
                // 4. ADD RAX, tmp
                format!(
                    "{e1_code}\n\
                     {e1_check}\n\
                     mov [rbp - 8*{tmp_pos}], rax\n\
                     {e2_code}\n\
                     {e2_check}\n\
                     add rax, [rbp - 8*{tmp_pos}]",
                )
            }
            Expr::Bin(BinOp::Eq, e1, e2) => {
                let e1_code = self.compile_expr(e1, stack);
                let (tmp_pos, new_stack) = stack.push("#@#@#".to_string());
                let e2_code = self.compile_expr(e2, &new_stack);
                format!(
                    "{e1_code}\n\
                     mov [rbp - 8*{tmp_pos}], rax\n\
                     {e2_code}\n\
                     cmp rax, [rbp - 8*{tmp_pos}]\n\
                     mov rcx, 3\n\
                     mov rdx, 1\n\
                     cmove rax, rcx\n\
                     cmovne rax, rdx"
                )
            }
            Expr::True => format!("mov rax, 3"),
            Expr::False => format!("mov rax, 1"),
            Expr::If(cond, e1, e2) => {
                let cond_code = self.compile_expr(cond, stack);
                let check_cond = check_ty(Ty::Bool, 22);
                let e1_code = self.compile_expr(e1, stack);
                let e2_code = self.compile_expr(e2, stack);
                let lbl = self.fresh_label();

                format!(
                    "{cond_code}\n\
                     {check_cond}\n\
                     cmp rax, 1\n\
                     je if_false_{lbl}\n\
                     if_true_{lbl}:\n\
                     {e1_code}\n\
                     jmp if_exit_{lbl}\n\
                     if_false_{lbl}:\n\
                     {e2_code}\n\
                     if_exit_{lbl}:"
                )
                /*
                   <cond>
                   cmp rax, 0
                   je if_false
                  if_true:
                   <e1>
                   jmp if_exit
                  if_false:
                   <e2>
                  if_exit:
                */
            }
            Expr::Input => format!("mov rax, rdi"),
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
    let mut ctx = Ctxt::new();
    let code = ctx.compile_expr(&expr, &Stack::new());

    let asm_program = format!(
        "section .text\n\
        global our_code_starts_here\n\
        extern snek_error\n\
        label_panic_error:\n\
        push rsp\n\
        call snek_error\n\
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
