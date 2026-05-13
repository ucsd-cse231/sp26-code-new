# sp26-code

In class lecture code for SP26 CSE 231

## Checklist

- [*] test
- [*] expr
- [*] parse
- [*] eval
- [] compile

## week1-inc

## week2-let

## week2-bin

## week2-if

true/false/if/eq
false=0, true=1
test?

update start.rs
labels
test?

_upcoming_

## week2-tag

tags!
numbers have lsb 0
true = 0b11
false= 0b01
test?
start.rs
test?

update ops
test?

update print
test?

runtime typing!
test?

## week3-set-block

```
  e ::= (set! x e)
      | (block e1 e2 ... en)
```

## week3-loop-break

```
  e ::= (loop e)
      | (break e)
```

## week4-print

```
  e ::= (print e)
```

1. Move `input` into `[rbp - 8.1]` (instead of squatting on `rdi`)

2. Modify `Input` so that we read from `input_var()`

3.

```rust
let input_pos = stack.get(&input_var()).unwrap();
format!("mov rax, [rbp - 8*{input_pos}]")
```

4. `Expr`, `parse`, `eval` ...

5. Export `snek_print` to assembly

6. Modify `Print` so that we

```asm
mov rdi, rax
call snek_print
```

5. Do the `rbp`/`rsp` dance in our-code starts here with hack for `vars = 1000`

## week4-fun

```
<prog> := <defn>+ <expr>

<defn> := (fun (<var> <var>)       <expr>)
        | (fun (<var> <var> <var>) <expr>)

<expr> := …
        | (<name> <expr>)
        | (<name> <expr> <expr>)
```

```rust
struct Defn {
  name: String,
  params: Vec<String>,
  body: Box<Expr>,
}

enum Expr {
  // ...
  Call1(String, Box<Expr>),
  Call2(String, Box<Expr>, Box<Expr>),
}

pub struct Prog {
  defns: Vec<Defn>,
  main: Expr,
}
```

```clojure
; 101
(fun (incr x)
  (+ x 1))

(incr 100)
```

```clojure
; 120
(fun (fac n)
  (if (= n 0)
    1
    (* n (fac (sub1 n)))))

(fac 5)
```

- grammar
- tests/semantics
- parser
- eval
- compile-def
- compile-call
- compile-main
- fun-entry (vars = 1000)

## week5-tailrec

1. le: (Skippable, just use `=` for tests)

- parse, eval, compile

2. test /semantics

- fun2.snek (with INPUT = 1000000 OUTPUT = 500000500000)
- do not want stack overflow!

3. what is a TAIL CALL?

- examples by rewriting / haskell style

4. intuition for how to compile tail calls?

- side-by-side asm (`asm/fun2_rec.s` vs `asm/fun2_tr.s`)

5. identifying tail calls

- grammar
- example
- tr: bool in `compile-expr`

6. implementing tail calls

- compile-def: `body_label` (after STACK SETUP, before actual body)
- compile-call: if tr, then jump to `fun_body` instead of call

7. pitfalls

- mutual rec
- multipe args

## week6-heap

- <expr> := … | nil | (vec <expr> <expr>) | (vec-get <expr> 0) | (vec-get <expr> 1)
- tests/semantics
- abstract-syntax
- parser
- eval
- compile: tags
- runtime
  - alloc
  - print
- compile: vec
- compile: vec-get

```
<defn> := (fun (<var> <var>)       <expr>)
        | (fun (<var> <var> <var>) <expr>)

<expr> := …
        | (<defn>)
        | (<name> <expr>)
        | (<name> <expr> <expr>)
```

our_code_starts_here:
{entry_code}\n\
 ; mov [rbp - 8*{input_pos}], rdi\n\
 mov r11, rsi\n\
 {code}\n\
 {exit_code}\n\
 {exit_lbl}:\n\
 ret\n\
 {defns}

1. USE the old `compile_defn`

(fun (f x1 x2...) BODY)

jmp funny_label_f
{entry}
{body}
{exit}
funny_label_f:
