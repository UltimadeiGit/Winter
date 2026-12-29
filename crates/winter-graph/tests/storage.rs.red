## file
at: file
kind: overview
concepts: paged-storage background-job
hash: 377efd761a6e

The graph as storage, without rules: does it hold what was put into it, through snapshots, jobs, merges and being written down?

Two styles, and templates for both:

- **Random changes against a plain copy** ([[#change]]). For anything that must hold after *every* sequence of changes. It finds what nobody thought of.
- **A small graph and one situation** ([[#pair]]). For a case you can name, such as a conflict.

`a_graph_read_back_goes_on_like_the_first` uses the same random changes to compare a graph with one restored from its image ([[crates/winter-graph/src/graph/image.rs]]), after 300 more changes to both.

A new way to change the graph needs a line in `change`, or none of the random tests will ever try it.

## change
at: 46-107
sym: fn change
kind: runtime
hash: a0ec0dc1bbfe

Does one random thing to the graph, and the same to `Plain`, which is only two lists and too simple to be wrong. `compare` then checks that both agree, from every side: counts, nodes by class, attributes, and each node's edges out, in and both ways.

The numbers from the generator come from a seed, so a failure happens again in the next run. There is no message with the seed in it: print it while you look.

## job-alone
at: 182-205
sym: fn a_job_alone_gives_the_same_graph
kind: invariant
concepts: background-job
hash: 49378e4f9118
up: a326611d

The same random changes in a job. Afterwards every number that the test kept has to go through `moved`, even though nothing else touched the live graph. A game must do so too: **an id from inside a job means nothing outside until `moved` has translated it** ([[crates/winter-graph/src/job.rs#merge]]).

## pair
at: 230-255
sym: struct Pair
kind: usage
hash: 5b92afa3bb84

Two nodes, an edge and the numbers of three attributes: enough for nearly every conflict. Take it apart with `let Pair { graph: mut live, nodes: [x, y], .. } = pair();`.

## changed
at: 257-273
sym: fn says_exactly_what_changed
kind: invariant
concepts: changes-since
hash: cd4ff38e2a0b

A deleted node and the new one in its place have the same `place` and are different nodes. `changes_since` gives places, so whoever draws the graph has to look at what is there now, and cannot assume it is the same thing altered.

## both-sides
at: 275-330
sym: fn both_sides_changes_survive_a_merge
kind: runtime
concepts: background-job
hash: 278a9ce9d39d

Everything that can hold an id is tried at once: an attribute, an array, an object and a global. The array has four cases in a row: an old node, a new one, one that was made and deleted in the job, and an object. After the merge the third is `null`.

The live graph adds three nodes meanwhile, on purpose: they get the same numbers as the job's own, so a merge that forgot to translate one would point at the wrong node and not at nothing.

## conflicts
at: 332-370
sym: fn a_conflict_is_reported_and_changes_nothing
kind: invariant
hash: f740f8524b42
up: 270f4f5f

A table of (what the job does, what the game does, the conflict). **To add a conflict, add a line.**

The last check in the loop matters as much as the first: a refused merge must leave the live graph as it was, so `merge_into` looks for every conflict before it writes anything ([[crates/winter-graph/src/job.rs#check]]). It only compares counts, so a half-done merge that changed a value would slip through.
