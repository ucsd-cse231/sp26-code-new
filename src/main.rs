use std::env;
use std::fs::File;
use std::io::prelude::*;

use expr::Expr;
use im::HashMap;

use crate::expr::{BinOp, Ty, input_var};

pub mod expr;

const TRUE: i64 = 7;
const FALSE: i64 = 3;
const NIL: i64 = 9;

struct Stack {
    size: usize,
    map: HashMap<String, i32>,
}

impl Stack {
    fn new(args: &[String]) -> Stack {
        let mut map = HashMap::new();
        for (i, arg) in args.iter().enumerate() {
            map = map.update(arg.to_string(), -((i + 2) as i32));
        }
        Self { size: 0, map }
    }

    fn push(&self, x: String) -> (i32, Stack) {
        let size = self.size + 1;
        let map = self.map.update(x, size as i32);
        (size as i32, Self { size, map })
    }

    fn get(&self, x: &String) -> Option<i32> {
        self.map.get(x).copied()
    }
}

// Does *not* modify `rax`; pass `yolo = true` to skip type checking and just return an empty string
fn test_type(ty: Ty, code: usize, yolo: bool) -> String {
    if yolo {
        return "".to_string();
    }

    let expected = match ty {
        Ty::Num => 0,
        Ty::Bool => 1,
    };
    format!(
        "mov rcx, rax\n\
         and rcx, 1\n\
         cmp rcx, {expected}\n\
         mov rcx, {code}\n\
         cmovne rdi, rcx\n\
         jne label_error"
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

    fn compile_expr(&mut self, e: &Expr, stack: &Stack, brk_lbl: &str, tr: bool) -> String {
        match e {
            Expr::Num(n) => format!("mov rax, {}", *n << 1),
            Expr::Add1(e1) => {
                let e1_code = self.compile_expr(e1, stack, brk_lbl, false);
                format!(
                    "{e1_code}\n\
                     add rax, 2",
                )
            }
            Expr::Sub1(e1) => {
                let e1_code = self.compile_expr(e1, stack, brk_lbl, false);
                format!(
                    "{e1_code}\n\
                     sub rax, 2",
                )
            }
            Expr::Neg(e1) => {
                let e1_code = self.compile_expr(e1, stack, brk_lbl, false);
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
                let e1_code = self.compile_expr(e1, stack, brk_lbl, false);
                let (x_pos, new_stack) = stack.push(x.to_string());
                let e2_code = self.compile_expr(e2, &new_stack, brk_lbl, tr);
                format!(
                    "{e1_code}\n\
                     mov [rbp - 8*{x_pos}], rax\n\
                     {e2_code}",
                )

                // 1. compute e1 into RAX
                // 2. SAVE RAX at the position for x
                // 3. compute e2
            }
            Expr::Bin(BinOp::Eq, e1, e2) => {
                let e1_code = self.compile_expr(e1, stack, brk_lbl, false);
                let (tmp_pos, new_stack) = stack.push("#@#@#".to_string());
                let e2_code = self.compile_expr(e2, &new_stack, brk_lbl, false);
                format!(
                    "{e1_code}\n\
                     mov [rbp - 8*{tmp_pos}], rax\n\
                     {e2_code}\n\
                     cmp rax, [rbp - 8*{tmp_pos}]\n\
                     mov rcx, {TRUE}\n\
                     mov rdx, {FALSE}\n\
                     cmove rax, rcx\n\
                     cmovne rax, rdx"
                )
            }
            Expr::Bin(BinOp::Le, e1, e2) => {
                let e1_code = self.compile_expr(e1, stack, brk_lbl, false);
                let (tmp_pos, new_stack) = stack.push("#@#@#".to_string());
                let e2_code = self.compile_expr(e2, &new_stack, brk_lbl, false);
                format!(
                    "{e1_code}\n\
                     mov [rbp - 8*{tmp_pos}], rax\n\
                     {e2_code}\n\
                     cmp rax, [rbp - 8*{tmp_pos}]\n\
                     mov rcx, {TRUE}\n\
                     mov rdx, {FALSE}\n\
                     cmovge rax, rcx\n\
                     cmovl  rax, rdx"
                )
            }
            Expr::Bin(BinOp::Add, e1, e2) => {
                // 1. COMPILE e1 into RAX
                let e1_code = self.compile_expr(e1, stack, brk_lbl, false);
                let e1_test = test_type(Ty::Num, 99, false);

                // 2. SAVE RAX as tmp on stack
                let (tmp_pos, new_stack) = stack.push("#@#@#".to_string());
                let e2_code = self.compile_expr(e2, &new_stack, brk_lbl, false);
                let e2_test = test_type(Ty::Num, 33, false);
                // 3. COMPILE e2 into RAX
                // 4. ADD RAX, tmp

                format!(
                    "{e1_code}\n\
                     {e1_test}\n\
                     mov [rbp - 8*{tmp_pos}], rax\n\
                     {e2_code}\n\
                     {e2_test}\n\
                     add rax, [rbp - 8*{tmp_pos}]",
                )
            }

            Expr::Bin(BinOp::Mul, e1, e2) => {
                // 1. COMPILE e1 into RAX
                let e1_code = self.compile_expr(e1, stack, brk_lbl, false);
                let e1_test = test_type(Ty::Num, 99, false);

                // 2. SAVE RAX as tmp on stack
                let (tmp_pos, new_stack) = stack.push("#@#@#".to_string());
                let e2_code = self.compile_expr(e2, &new_stack, brk_lbl, false);
                let e2_test = test_type(Ty::Num, 33, false);
                // 3. COMPILE e2 into RAX
                // 4. MUL RAX, tmp
                // 5. SAR RAX, 1 (to shift back down by 1 bit, since we doubled all numbers)
                format!(
                    "{e1_code}\n\
                     {e1_test}\n\
                     mov [rbp - 8*{tmp_pos}], rax\n\
                     {e2_code}\n\
                     {e2_test}\n\
                     imul rax, [rbp - 8*{tmp_pos}]\n\
                     sar rax, 1",
                )
            }

            Expr::True => format!("mov rax, {TRUE}"), // 0b111
            Expr::False => format!("mov rax, {FALSE}"), // 0b011
            Expr::If(cond, e1, e2) => {
                let cond_code = self.compile_expr(cond, stack, brk_lbl, false);
                let cond_test = test_type(Ty::Bool, 44, false);
                let e1_code = self.compile_expr(e1, stack, brk_lbl, tr);
                let e2_code = self.compile_expr(e2, stack, brk_lbl, tr);
                let lbl = self.fresh_label();

                format!(
                    "{cond_code}\n\
                     {cond_test}\n\
                     cmp rax, {FALSE}\n\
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
                   cmp rax, {FALSE}
                   je if_false
                  if_true:
                   <e1>
                   jmp if_exit
                  if_false:
                   <e2>
                  if_exit:
                */
            }
            Expr::Input => {
                let input_pos = stack.get(&input_var()).unwrap();
                format!("mov rax, [rbp - 8*{input_pos}]")
            }
            Expr::Set(x, e) => {
                let x_pos = match stack.get(x) {
                    Some(x_pos) => x_pos,
                    None => panic!("ERROR: unbound variable `{x}`"),
                };
                let e_code = self.compile_expr(e, stack, brk_lbl, false);
                format!(
                    "{e_code}\n\
                     mov [rbp - 8*{x_pos}], rax",
                )
            }
            Expr::Block(es) => {
                let n = es.len();
                es.iter()
                    .enumerate()
                    .map(|(i, e)| self.compile_expr(e, stack, brk_lbl, i != n - 1))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
            Expr::Loop(body) => {
                let lbl = self.fresh_label();
                let start_lbl = format!("loop_start_{lbl}");
                let exit_lbl = format!("loop_exit_{lbl}");
                let body_code = self.compile_expr(body, stack, &exit_lbl, false);
                format!(
                    "{start_lbl}:\n\
                     {body_code}\n\
                     jmp {start_lbl}\n\
                     {exit_lbl}:"
                )
            }
            Expr::Break(e) => {
                let e_code = self.compile_expr(e, stack, brk_lbl, false);
                format!(
                    "{e_code}\n\
                     jmp {brk_lbl}"
                )
            }
            Expr::Print(e) => {
                let e_code = self.compile_expr(e, stack, brk_lbl, false);
                format!(
                    "{e_code}\n\
                     mov rdi, rax\n\
                     push r11\n\
                     call snek_print\n\
                     pop r11"
                )
            }
            Expr::Call1(f, e) => {
                let e_code = self.compile_expr(e, stack, brk_lbl, false);
                let f_label = entry_label(f);
                let f_body_label = body_label(f);
                if tr {
                    format!(
                        "{e_code}\n\
                         mov [rbp - 8*-2], rax\n\
                         jmp {f_body_label}"
                    )
                } else {
                    format!(
                        "{e_code}\n\
                         push rax\n\
                         call {f_label}\n\
                         add rsp, 8"
                    )
                }
            }
            Expr::Call2(f, e1, e2) => {
                let e1_code = self.compile_expr(e1, stack, brk_lbl, false);
                let (tmp_pos, new_stack) = stack.push("#@#@#".to_string());
                let e2_code = self.compile_expr(e2, &new_stack, brk_lbl, false);
                let f_label = entry_label(f);
                let f_body_label = body_label(f);
                if tr {
                    // TAIL CALL
                    format!(
                        "{e1_code}\n\
                         mov [rbp - 8*{tmp_pos}], rax\n\
                         {e2_code}\n\
                         mov [rbp - 8*-3], rax\n\
                         mov rax, [rbp - 8*{tmp_pos}]\n\
                         mov [rbp - 8*-2], rax\n\
                         jmp {f_body_label}"
                    )
                } else {
                    // REGULAR CALL
                    format!(
                        "{e1_code}\n\
                         mov [rbp - 8*{tmp_pos}], rax\n\
                         {e2_code}\n\
                         push rax\n\
                         mov rax, [rbp - 8*{tmp_pos}]\n\
                         push rax\n\
                         call {f_label}\n\
                         add rsp, 16"
                    )
                }
            }
            Expr::Nil => format!("mov rax, {NIL}"), // 0b1001
            Expr::Vec(e1, e2) => {
                // r11 --> [...]
                let e1_code = self.compile_expr(e1, stack, brk_lbl, false);
                let (tmp_pos, new_stack) = stack.push("#@#@#".to_string());
                let e2_code = self.compile_expr(e2, &new_stack, brk_lbl, false);
                format!(
                    "{e1_code}\n\
                     mov [rbp - 8*{tmp_pos}], rax\n\
                     {e2_code}\n\
                     mov [r11 + 8], rax\n\
                     mov rax, [rbp - 8*{tmp_pos}]\n\
                     mov [r11], rax\n\
                     mov rax, r11\n\
                     add r11, 16\n\
                     add rax, 1"
                )
            }

            Expr::Get(e, idx) => {
                let e_code = self.compile_expr(e, stack, brk_lbl, false);
                let idx = match idx {
                    expr::Index::Zero => 0,
                    expr::Index::One => 1,
                };
                format!(
                    "{e_code}\n\
                     ; CHECK TYPE\n\
                     sub rax, 1\n\
                     mov rax, [rax + {idx}*8]"
                )
            }
            Expr::Fun(defn) => todo!("FUN"),
        }
    }

    fn compile_defn(&mut self, defn: &expr::Defn) -> String {
        let label = entry_label(&defn.name);
        let body_label = body_label(&defn.name);
        let entry = compile_entry(&defn.body);
        let stack = Stack::new(&defn.params[..]);
        let body = self.compile_expr(&defn.body, &stack, &exit_label(), true);
        let exit = compile_exit();

        format!(
            "{label}:\n\
             {entry}\n\
             {body_label}:\n\
             {body}\n\
             {exit}"
        )
    }
}

fn entry_label(name: &str) -> String {
    format!("fun_start_{name}")
}

fn body_label(name: &str) -> String {
    format!("fun_body_{name}")
}

fn exit_label() -> String {
    "program_exit".to_string()
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();

    let in_name = &args[1];
    let out_name = &args[2];

    let mut in_file = File::open(in_name)?;
    let mut in_contents = String::new();
    in_file.read_to_string(&mut in_contents)?;

    let prog = expr::parse(&in_contents);
    println!("TRACE: parsed-program is {prog:?}");
    let mut ctx = Ctxt::new();

    let exit_lbl = exit_label();
    let (input_pos, stack) = Stack::new(&[]).push(input_var());
    let entry_code = compile_entry(&prog);
    let code = ctx.compile_expr(&prog, &stack, &exit_lbl, false);

    let exit_code = compile_exit();
    // let defns = prog
    //     .defns
    //     .iter()
    //     .map(|defn| ctx.compile_defn(defn))
    //     .collect::<Vec<_>>()
    //     .join("\n");

    let asm_program = format!(
        "section .text\n\
        global our_code_starts_here\n\
        extern snek_error\n\
        extern snek_print\n\
        label_error:\n\
        push rsp ; stack alignment? not really needed\n\
        call snek_error\n\
        our_code_starts_here:\n\
        {entry_code}\n\
        mov [rbp - 8*{input_pos}], rdi\n\
        mov r11, rsi\n\
        {code}\n\
        {exit_code}\n\
        {exit_lbl}:\n\
        ret"
    );

    let mut out_file = File::create(out_name)?;
    out_file.write_all(asm_program.as_bytes())?;

    Ok(())
}

fn compile_entry(e: &Expr) -> String {
    let vars = 1 + max_vars(e);
    format!(
        "push rbp\n\
         mov rbp, rsp\n\
         sub rsp, 8*{vars}"
    )
}

fn compile_exit() -> String {
    format!(
        "mov rsp, rbp\n\
         pop rbp\n\
         ret"
    )
}

fn max_vars(e: &Expr) -> usize {
    match e {
        Expr::Num(_) | Expr::True | Expr::False | Expr::Input | Expr::Var(_) | Expr::Nil => 0,
        Expr::Add1(e)
        | Expr::Sub1(e)
        | Expr::Neg(e)
        | Expr::Loop(e)
        | Expr::Break(e)
        | Expr::Print(e)
        | Expr::Call1(_, e)
        | Expr::Set(_, e)
        | Expr::Get(e, _) => max_vars(e),
        Expr::If(cond, e1, e2) => max_vars(cond).max(max_vars(e1)).max(max_vars(e2)),
        Expr::Bin(_, e1, e2)
        | Expr::Let(_, e1, e2)
        | Expr::Call2(_, e1, e2)
        | Expr::Vec(e1, e2) => 1 + max_vars(e1).max(max_vars(e2)),
        Expr::Block(es) => es.iter().map(|e| max_vars(e)).max().unwrap_or(0),
        Expr::Fun(defn) => todo!("MAX-VARS-FUN"),
    }
}
