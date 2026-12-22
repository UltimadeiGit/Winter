//! Someone who knows the way. Writes the script of a whole game while playing it,
//! by the same controls as anyone.

use std::{fmt::Write, path::Path};

use glam::{Vec2, vec3};
use winter::app::{Config, Script, run_script};

use crate::{
    game::{Crease, bindings},
    pages::{PAGES, Picture, SIZE},
    world::{Failure, Move, World, scrap_middle},
};

struct Player<'a> {
    game: &'a mut Crease,
    script: String,
    tick: u64,
}

impl Player<'_> {
    /// Does something, then lets some ticks go by.
    fn act(&mut self, what: &str, ticks: u64) -> Result<(), Failure> {
        let mut part = String::new();
        if !what.is_empty() {
            writeln!(part, "0 {what}")?;
            writeln!(self.script, "{} {what}", self.tick)?;
        }
        writeln!(part, "{ticks} end")?;
        let part = Script::parse(&part, &bindings()).map_err(|e| e.to_string())?;
        run_script(self.game, &part, Path::new("."), &Config::default())
            .map_err(|e| e.to_string())?;
        self.tick += ticks;
        Ok(())
    }

    fn settle(&mut self) -> Result<(), Failure> {
        for _ in 0..200 {
            if !self.game.situation().busy {
                return Ok(());
            }
            self.act("", 6)?;
        }
        Err("the paper never comes to rest".into())
    }

    fn walk(&mut self, to: usize) -> Result<(), Failure> {
        for _ in 0..4000 {
            let now = self.game.situation();
            if !now.playing {
                break;
            }
            let from = now.world.reach();
            let mut next = to;
            while from
                .get(&next)
                .is_some_and(|&f| f != now.world.on && f != next)
            {
                next = from[&next];
            }
            let Some(lies) = now.world.lies[next] else {
                return Err("there is no way there".into());
            };
            let goal = lies.to.transform_point2(scrap_middle(next));
            let way = goal - now.at;
            if now.world.on == to && way.length() < 0.08 {
                break;
            }
            let push = now.frame.transform_vector3(vec3(way.x, 0.0, -way.y));
            let stick = Vec2::new(push.x, -push.z).normalize_or_zero();
            self.act(&format!("axis move {:.3} {:.3}", stick.x, stick.y), 3)?;
        }
        self.act("axis move 0 0", 3)
    }

    /// Where to pick up a key, if there is one.
    fn key(world: &World) -> Option<usize> {
        let whole = world.whole.iter().flatten();
        let halves = whole.filter(|&&h| world.half(h).picture == Picture::Key);
        let mut scraps = halves.map(|&h| (world.half(h).at[1] * SIZE + world.half(h).at[0]) * 4);
        let reach = world.reach();
        scraps.find(|s| reach.contains_key(s))
    }

    fn page(&mut self, page: usize) -> Result<(), Failure> {
        for _ in 0..40 {
            if !self.game.situation().playing {
                return Ok(());
            }
            let world = self.game.situation().world.clone();
            if let Some(key) = Self::key(&world) {
                self.walk(key)?;
                continue;
            }
            let moves = world.solve().ok_or("there is no way to the crane")?;
            match moves.first() {
                Some(&Move::Fold(crease, from)) => {
                    self.walk(from)?;
                    while self.game.situation().chosen != crease {
                        self.act("tap next", 4)?;
                    }
                    self.act("", 60)?;
                    self.act("tap fold", 3)?;
                }
                Some(&Move::Unfold(from)) => {
                    self.walk(from)?;
                    self.act("tap unfold", 3)?;
                }
                None => {
                    let reach = world.reach();
                    let mut there = reach.keys().filter(|&&s| {
                        let front = world.sees(s, true);
                        PAGES[page].ground(front, s / 4 % SIZE, s / 4 / SIZE) == b'S'
                    });
                    let to = *there.next().ok_or("the crane has gone")?;
                    self.walk(to)?;
                }
            }
            self.settle()?;
            self.act("", 40)?;
        }
        Err(format!("page {} takes too long: {}", page + 1, self.game.describe()).into())
    }
}

/// Plays from the first page to the end, and returns the script of it.
pub fn play(game: &mut Crease) -> Result<String, Failure> {
    let mut player = Player {
        game,
        script: String::new(),
        tick: 0,
    };
    for page in 0..PAGES.len() {
        while !player.game.situation().playing {
            player.act("", 12)?;
        }
        player.page(page)?;
        while !player.game.situation().playing && !player.game.situation().last_folds {
            player.act("", 12)?;
        }
    }
    for _ in 0..4 {
        player.act("", 340)?;
        player.act("tap fold", 6)?;
    }
    player.act("", 1400)?;
    writeln!(player.script, "{} end", player.tick)?;
    Ok(player.script)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_can_be_played_to_its_end() {
        let mut first = Crease::new(0).unwrap();
        let script = play(&mut first).unwrap();
        assert!(first.is_over(), "{}", first.describe());
        // The same buttons and sticks, all in one go, on a new game.
        let script = Script::parse(&script, &bindings()).unwrap();
        let mut again = Crease::new(0).unwrap();
        run_script(&mut again, &script, Path::new("."), &Config::default()).unwrap();
        assert!(again.is_over(), "{}", again.describe());
    }

    #[test]
    fn a_gamepad_can_do_everything() {
        assert!(bindings().beyond_gamepads().is_empty());
    }
}
