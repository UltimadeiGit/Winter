Notes on the stack: how recursion is stopped before it ends the program.

## file
at: file
kind: overview rationale
concepts: subpattern computation
hash: a108fb496768
up: 797dcc12

A stack that overflows ends the program, with no error to catch. So the engine asks `is_low` before it goes deeper, and makes an error of it in time ([[crates/winter-graph/src/engine.rs#stack]]).

It compares the address of a local variable with the end of this thread's stack. **Counting calls would not do**: how much one takes depends on the rule and on the build, and how much there is depends on the thread. Seasons, for one, makes a thread of its own with 64 MiB.

`RESERVE` is for what goes on between two looks: the steps of one pattern, or an expression. A pattern with hundreds of steps could use more.

**Windows and Linux are asked where the stack ends**, and these are the only calls to the system in the crate. For Windows it is one function with plain arguments, so it is declared here. Linux needs a `pthread_attr_t`, whose size depends on the processor, so `libc` is used rather than a guess at it.

**Only with glibc.** By musl's design, asking about the main thread gives the part of the stack in use so far and not how far it may grow, which would make errors of rules that are fine. (From knowledge of musl, not tried.) There, and on macOS, `bounds` gives 0, so nothing is ever low, and endless recursion ends the program.
