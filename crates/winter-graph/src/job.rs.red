Notes on working in the background.

## file
at: file
kind: overview
concepts: background-job snapshot
hash: b54ace28e0c4

Runs a closure on a copy of the graph in another thread, and either hands over the copy or merges what it changed into the live graph. The public part is short: [[#background]], `is_finished`, `into_result` and [[#merge]].

Merging compares three graphs: `start` (when the job began), `done` (the job's), and `live`. The steps are [[#find]], [[#check]] and [[#apply]]. Everything rests on pages that are shared and so need no comparing ([[concept:paged-storage]]).

Tests: [[crates/winter-graph/tests/storage.rs#file]].

## moved
at: 12-27
sym: pub struct Job<T> {
kind: usage pitfall
concepts: background-job
hash: c1260afccf1a

A job that adds a node gives it a place in its *own* graph. The live graph may have used that place in the meantime. So after a merge, **every id of something the job made must be translated**: `moved.node(id)`. Ids of things that were there before stay as they are, and `moved` gives those back unchanged, so it is always safe to ask. Forgetting this gives a node that seems right until the game did something while the job ran.

Attributes that hold ids are translated for you ([[#values]]). What the job *returns* to Rust is not.

There is no translation for graphs in `Moved`'s public part: `node`, `edge` and `object` only.

## conflict
at: 29-45
sym: pub enum Conflict {
kind: purpose
concepts: background-job
hash: 2801eb09139f

Why a merge was refused. In every case the live graph is just as it was. `Failed` means that the job panicked. The payload is the panic's own, and `Display` gets the text out of it.

Run the job again, or give up what it was for. The ids in a conflict are those of the *start*, which the live graph knows if the thing still exists.

## background
at: 74-106
sym: impl Graph {
kind: usage runtime
concepts: background-job
hash: fa89642c32f5
up: 797dcc12

Takes two snapshots: one to work on, one to compare with later. Cheap, but while they exist, each page the game writes to is copied once.

An engine is not included. Make one inside the closure from a cloned `Arc<Program>`, or move one in, along with a whole copy of the world.

The 64 MiB of stack are for recursive patterns ([[crates/winter-graph/src/engine.rs#stack]]). **So a rule can work in a job and go too deep on the main thread**, which is an error there.

A job cannot be stopped. Dropping it lets the thread run to its end, and nothing limits how many run at once. `into_result` and `merge_into` *wait* if it is not finished.

## merge
at: 108-120
sym: pub fn merge_into(
kind: usage pitfall
concepts: background-job
ask: activity:explain-two-bridges
hash: b145ff6118b0

All or nothing: a conflict, or everything the job did.

**A merge does not know what the job only looked at.** A job that adds a bridge because there was none will add it even if the game has added one meanwhile. In a test, a rule guarded by `negative { :B; }` ran in a job and in the game, and the merge gave *two* `B`s and no conflict. Either keep that part of the world still while the job runs, or make both sides write to something in common, such as a counter on the place where the bridge goes. Then they conflict.

**The job's random numbers are not taken over.** After a merge, the live graph draws the numbers it would have drawn without the job.

Try [[activity:explain-two-bridges]].

## same
at: 138-169
sym: /// Whether an element is the same one, unaltered
kind: invariant pitfall
concepts: changes-since subgraph
hash: ffc44150cb6d
up: 0dfd3d06

What "changed" means, for merging and for [[crates/winter-graph/src/graph.rs#changes]].

- **A node's edges are not part of the node.** Both sides can add edges to one node with no conflict.
- An edge's ends *are* part of it.
- Values are compared as well as pointers, so writing a value and putting it back is no change.
- Inner graphs are compared by what is in them, if they are not the very same memory. Entering one gives it memory of its own, so `in x.inside { ... }` with a mere `test` in the job and in the game would look like two changes otherwise. **If both sides did change something in it, that is a conflict**, `Conflict::Graph`, even if they changed different nodes. Inner graphs are not merged.
- Random numbers are not compared. After a merge the live graph goes on with its own.

## changes
at: 123-136
sym: struct Changes {
kind: purpose
concepts: background-job
hash: 3e95f317f5cd

What a job did, as lists of places. A place can be in `deleted` *and* `created`: the old node there was deleted and a new one took its place.

## find
at: 191-258
sym: fn find(start: &Graph
kind: runtime
concepts: background-job
hash: 37185260282d

Compares `start` with `done`, page by page. The generation tells "the same node, altered" from "another node in the same place". Something the job made and deleted again leaves no trace here, though an attribute may still name it. See [[#values]].

## check
at: 260-308
sym: fn check(&self, start
kind: invariant subgoals
concepts: background-job
hash: 24cfe78526b2

Every reason to refuse, before anything is touched. This only reads, which is what makes "the live graph is unchanged" true. A new check belongs here, never in [[#apply]].

1. What the job changed or deleted must be unaltered in the live graph.
2. A node the job deleted must have no edges in the live graph that the job did not know of. They would vanish with it.
3. Edges the job made or moved need nodes that still exist.
4. The same for objects, inner graphs and globals.

What the *game* changed and the job did not is no concern. It is simply kept.

## apply
at: 310-388
sym: fn apply(&self, start
kind: runtime invariant
concepts: background-job
hash: 6cdb907ed0d2

The order matters and each step relies on those before:
1. edges are deleted;
2. everything new is made, with default values, and old ids are noted against new;
3. changed elements are retyped, and edges moved;
4. **only then nodes are deleted**, or they would take edges with them that the job had moved away;
5. values are copied, since they may name anything made in step 2;
6. globals.

Order of creation is by place, not by when the job made them, so searches may find new elements in another order than in the job.

A test covers the case behind step 4: `a_job_can_move_an_edge_away_and_delete_the_node` in [[crates/winter-graph/tests/storage.rs#file]].

## values
at: 391-455
sym: impl Moved {
kind: runtime
concepts: background-job
hash: a1ff5bd46627

Translates ids inside values, arrays included. The hard case is something the job made *and* deleted: an attribute may still name it. It exists nowhere now, and the live graph may have given the same number to another node. `knew` asks whether the start had already seen that id. If not, and it was not created either, it becomes `null`.

If you add a kind of value that holds an id, add it to `value`. Nothing else will remind you.
