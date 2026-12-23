Notes on the small program behind [[demo:whole-game]].

## file
at: file
kind: overview usage
concepts: winter:scripted-play
hash: febc1f31feb5

Takes a script of nothing but `shot` lines, mixes them into [[play.script]] by tick, and plays the result with the real game. So you choose only when to look, and don't need the 960 lines of steering in front of you.

An `end` earlier than 5,246 stops the game there. If you add steering of your own, everything recorded after it will miss, as the bird is somewhere else.
