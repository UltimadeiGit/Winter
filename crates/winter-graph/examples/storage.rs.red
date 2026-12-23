## file
at: file
kind: overview
concepts: paged-storage
hash: 77b59964fc8d

How fast the graph is, on 200,000 nodes and 600,000 edges. Run it with `cargo run --release -p winter-graph --example storage`; without `--release` the numbers mean nothing.

The lines to compare are "write an attribute on every node" and "first 100 writes after a snapshot". In one run an ordinary write took 51 ns and one after a snapshot 3.2 µs. That gap is the price of a snapshot: it is paid by the first write to each page, not by the snapshot ([[crates/winter-graph/src/paged.rs#file]]).

**"Next 100 writes" is not the ordinary price.** The nodes fill 782 pages and the writes go to random ones, so most of the second hundred are again the first on their page. They took 2.4 µs each.

A template for measuring a change to the storage: run it before and after, and keep both outputs. `black_box` in `time` stops the compiler from leaving out work whose result nobody reads.

## random-order
at: 36-42
sym: let mut pick
kind: rationale
hash: 28c447c31a89

Nodes are picked at random, but with the same numbers each run. In order, each write would land beside the last and the processor's cache would hide most of the cost. `at >> 33` is used because the low bits of such a generator repeat quickly. The pages that this spreads writes over are the point ([[crates/winter-graph/src/paged.rs#file]]).

## merging
at: 73-93
sym: for size in
kind: runtime
concepts: background-job
hash: ba0b20830a4e
up: a326611d

The live graph gets a node of its own while the job is away, so the merge has to renumber what the job made ([[crates/winter-graph/src/job.rs#merge]]). Without that one line, this would time an easier case.

The cost should follow the size of the job, not of the graph. 10,000 nodes and edges took 6.4 ms in one run and 3.9 ms in another, a quarter of a frame or more at 60 a second. A game with bigger jobs would want to split them.
