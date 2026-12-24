Notes on the stack: how recursion is stopped before it ends the program.

## file
at: file
kind: overview rationale
concepts: subpattern computation
hash: 1694be55d218
up: 797dcc12

A stack that overflows ends the program, with no error to catch. So the engine asks `is_low` before it goes deeper, and makes an error of it in time ([[crates/winter-graph/src/engine.rs#stack]]).

It compares the address of a local variable with the end of this thread's stack. **Counting calls would not do**: how much one takes depends on the rule and on the build, and how much there is depends on the thread. Seasons, for one, makes a thread of its own with 64 MiB.

`RESERVE` is for what goes on between two looks: the steps of one pattern, or an expression. A pattern with hundreds of steps could use more.

**Only Windows is asked where the stack ends.** This is the only call to the system in the crate, and there is no crate for it because it is one function. On other systems `bounds` gives 0, so nothing is ever low, and endless recursion ends the program.
