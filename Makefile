UNAME := $(shell uname)

ifeq ($(UNAME), Linux)
ARCH := elf64
endif
ifeq ($(UNAME), Darwin)
ARCH := macho64
TARG := --target x86_64-apple-darwin
endif

test/%.s: test/%.snek src/main.rs
	cargo run -- $< test/$*.s

ifdef ASAN
RUSTC := rustc +nightly -Z sanitizer=address
else
RUSTC := rustc
endif

test/%.fun.run: test/%.funs runtime/start.rs
	nasm -f $(ARCH) -g test/$*.funs -o test/$*.o
	ar rcs test/lib$*.a test/$*.o
	$(RUSTC) $(TARG) -g -L test/ -lour_code:$* runtime/start.rs -o test/$*.fun.run

test/%.run: test/%.s runtime/start.rs
	nasm -f $(ARCH) -g test/$*.s -o test/$*.o
	ar rcs test/lib$*.a test/$*.o
	$(RUSTC) $(TARG) -g -L test/ -lour_code:$* runtime/start.rs -o test/$*.run

test:
	bash test.sh

clean:
	rm -rf test/*.a test/*.s test/*.run* test/*.o
