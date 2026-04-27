section .text
global our_code_starts_here
extern snek_error
extern snek_print
label_error:
push rsp                    ; stack alignment? not really needed
call snek_error

our_code_starts_here:
push rbp
mov rbp, rsp
sub rsp, 8*1
mov [rbp - 8*1], rdi
mov rax, [rbp - 8*1]
push rax
call fun_start_sum
add rsp, 8
mov rsp, rbp
pop rbp
ret
program_exit:
ret

fun_start_sum_helper:
push rbp                   ; SETUP FRAME
mov rbp, rsp
sub rsp, 8*3
body_sum_helper:
mov rax, [rbp - 8*-2]      ; IF (<= n 0)
mov [rbp - 8*1], rax
mov rax, 0
cmp rax, [rbp - 8*1]
mov rcx, 3
mov rdx, 1
cmovge rax, rcx
cmovl  rax, rdx
cmp rax, 1
je if_false_0              ; THEN BRANCH
if_true_0:
mov rax, [rbp - 8*-3]
jmp if_exit_0
if_false_0:                ; ELSE BRANCH
mov rax, [rbp - 8*-2]
sub rax, 2
mov [rbp - 8*1], rax       ; (sub1 n)
mov rax, [rbp - 8*-3]
mov [rbp - 8*2], rax
mov rax, [rbp - 8*-2]
add rax, [rbp - 8*2]       ; (+ acc n)

mov [rbp + 24], rax        ; TAIL-CALL (sum_helper ...)
mov rax, [rbp - 8*1]
mov [rbp + 16], rax
jmp body_sum_helper
if_exit_0:

mov rsp, rbp               ; TEARDOWN FRAME
pop rbp
ret


fun_start_sum:
push rbp
mov rbp, rsp
sub rsp, 8*2
mov rax, [rbp - 8*-2]
mov [rbp - 8*1], rax
mov rax, 0
push rax
mov rax, [rbp - 8*1]
push rax
call fun_start_sum_helper
add rsp, 16
mov rsp, rbp
pop rbp
ret