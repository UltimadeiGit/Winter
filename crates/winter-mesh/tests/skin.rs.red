Notes on the tests of winter-mesh.

## file
at: file
kind: overview usage
concepts: skin
hash: df7e79bbb85c
up: 1933c1b3

A template for testing anything that keeps a copy up to date: do random things to the original, follow along by patches, and compare with starting over (`patches_lead_to_what_starting_over_gives`). It then undoes all 60 patches, last to first, and expects the mesh it began with. That is what [[horizon:src/game.rs]] does when time runs backwards.

`drawn` compares triangles by what they look like, not by their number, because a skin that has lived through changes has its vertices in another order than a new one ([[crates/winter-mesh/src/skin.rs#places]]).

`moving_a_point_redoes_only_what_is_around_it` guards the promise that makes this worth having: 7 normals and no more, on a mesh of 10,201 points.

It also shows how to use a model with no rules: `syntax::load` on a `.gm` file, then `Model::new`.
