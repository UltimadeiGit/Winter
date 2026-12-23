Notes on the play-through: the whole game as a list of inputs.

## file
at: file
kind: overview usage pitfall
concepts: scripted-play
hash: 487ffca23bfe
up: 7718365f

The game played from the first step to the last picture by its real controls, in 11,312 ticks (94 seconds at 120 ticks a second). The test `it_can_be_played_to_the_end` runs it and checks that every stitch ends up in one cloth ([[src/game.rs#tests]]). Run it yourself with `cargo run --release -p selvedge -- run demos/selvedge/play.script OUT`. It takes no pictures, so it needs no graphics card and takes about three seconds. To see some, add lines such as `8000 shot end.png`. How scripts work: [[winter:crates/winter-app/src/script.rs#file]].

By tick:
1. **193**: pull the first tree, 167 stitches. **697**: knit the first bridge. **1121**: pull it back from the next island, since it's still your yarn ([[src/game.rs#loose-end]]).
2. **1465**: the second bridge. **1877**: pull the red knoll. **2486**: rib, at the foot of the cliff.
3. **3134**: lace, over the flowers. From **3240** the sheep walks at 0.6 of full speed, so as not to overtake the knitting.
4. **3772 to 5480**: strip three trees and a knoll. That gives 937 stitches, and the last gap takes 462. **4856**: `tap baa` brings back the 40 the moth ate. The baa at **3686** does nothing, as the moth is still back at the rib, more than 10 m away ([[src/game.rs#fly]]).
5. **5604**: cable, 42 rows of it.
6. **6640**: hold pull for 19 seconds, until there is no world. **9006**: hold knit until there is a blanket.

**Pitfall:** ticks and distances are tuned to this land and to `SPEED` ([[src/game.rs#constants]]). Move an island or change a rate, and the sheep is in the wrong place from then on. The test says where it ended up, which is the place to begin looking.
