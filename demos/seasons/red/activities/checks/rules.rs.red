Notes on the program that checks changes to the rules.

## file
at: file
kind: overview usage
hash: f66b2ece9276

What "Check" runs for [[activity:modify-seed]], [[activity:modify-fork]] and [[activity:make-stitch]]. It takes the game's own [[src/world.rs#file]] in by its path and plays with it, so it tests the rules in the sandbox and not a copy of them. [[red/activities/checks/rules.js#file]] builds and runs it.

Each check wants something new to work *and* something old to be left alone: seeds on the ground still rot, plants still grow large, nothing happens without a seed. Otherwise deleting the rule in question would pass.
