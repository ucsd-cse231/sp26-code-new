#!/bin/bash

cd "$(dirname "$0")"

fails=()

for snek in test/*.snek; do
    name=$(basename "$snek" .snek)
    first_line=$(head -1 "$snek" | sed 's/^; *//')
    input=""

    if [[ "$first_line" == INPUT\ * ]]; then
        input="${first_line#INPUT }"
        expected=$(sed -n '2p' "$snek" | sed 's/^; *//')
    else
        expected="$first_line"
    fi

    echo "test: ${name}.snek (expected: $expected)"

    # compile
    printf "  compiling ... "
    compile_out=$(make "test/${name}.run" 2>&1)
    if [ $? -ne 0 ]; then
        if [[ "$expected" == ERROR* ]] && echo "$compile_out" | grep -q "$expected"; then
            echo "ok (expected compile error)"
        else
            echo "FAIL"
            fails+=("$name")
        fi
        continue
    fi
    echo "ok"

    # execute and check
    printf "  running ... "
    if [ -n "$input" ]; then
        actual=$(./test/${name}.run "$input" 2>&1)
    else
        actual=$(./test/${name}.run 2>&1)
    fi
    actual=$(echo "$actual" | tail -1)
    if [ "$actual" != "$expected" ]; then
        echo "err (got: $actual)"
        fails+=("$name")
    else
        echo "ok"
    fi
done

if [ ${#fails[@]} -eq 0 ]; then
    echo "tests pass!"
else
    echo "FAILURES:"
    for f in "${fails[@]}"; do
        echo "  $f"
    done
fi
