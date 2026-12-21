# Graph engine

How `winter-graph` is built, and why. The language it has to support is in
[graph-language-coverage.md](graph-language-coverage.md).

## Aims beyond matching GrGen
1. **Expensive rewrites during play.** They run on another thread and land in one
   step, so the game can hide them behind an animation or a slow door.
2. **Small rewrites during play**, cheap enough to run every tick.
3. **Trying things out.** Keep a snapshot, make changes, go back if they are no good.
4. **Remembered causes.** Optionally, which rule made each element, and from what.

None of these change GrGen's syntax.

## Storage
- Everything is in pages of 256 items, shared between copies until written to.
  Snapshots, background work and going back all rest on this.
- Topology is apart from attributes, so matching touches little memory.
- An attribute has the same slot in every class that has it, so reading one never
  involves looking up the class.
- IDs carry a generation. One held after its element is deleted is known to be
  stale, even if the index has been used again.

## Background jobs
`graph.in_background(work)` runs on a snapshot. `job.is_finished()` says when it is
ready, and `job.merge_into(&mut graph)` lands it between ticks.

The merge compares three graphs: the one the job started from, the job's result,
and the live one. Changes on both sides are kept. If both changed the same
element or global variable, or one built on something the other deleted, the merge
reports the conflict and leaves the live graph as it was.

A job is not told if something it only *looked at* has changed since. A rule
that added a bridge because there was none can still land after the game has added
one. Until rules record what they matched, keep the part of the world a job reads
from changing, or check again after merging.

## Remembered causes (not built yet)
Recorded where a rule is applied: the rule, what it matched and what it made.
It belongs with rule application and is off unless asked for.
