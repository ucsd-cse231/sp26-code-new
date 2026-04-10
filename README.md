# sp26-code

In class lecture code for SP26 CSE 231

_done_

- week1-inc
- week2-let
- week2-bin

_upcoming_

- week2-if

  true/false/if/eq
  false=0, true=1
  test?

  update start.rs
  labels
  test?

- week2-tag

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

- week3-set-block

```
  e ::= (set! x e)
      | (block e1 e2 ... en)
```

- parse
- test
- eval
- compile

- week3-loop-break

```
  e ::= (loop e)
      | (break e)
```

```
; sum
(let (res 0)
  (let (i 1)
    (loop
      (if (= i input)
          (break res)
          (block
             (set! res (+ res 10))
             (set! i (+ i 1)))))))
```

```
; sum
(let (res 0)
  (let (i 1)
    (loop
      (if (= i (+ input 1))
          (break res)
          (block
             (set! res (+ res i))
             (set! i (+ i 1)))))))
```

```
; factorial
(let (res 0)
  (let (i 1)
    (loop
      (if (= i (+ input 1))
          (break res)
          (block
             (set! res (* res i))
             (set! i (+ i 1)))))))
```
