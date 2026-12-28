//! Cadence: interactive graph-grammar adaptive audio demo for Winter.

mod game;

use std::path::Path;

use winter::app::{Config, Script, run_script, run_window};

use game::{Cadence, Failure};

const HELP: &str = "\
Cadence shows Winter's graph-grammar audio engine in action: vertical sample-locked
stems, horizontal bar-quantized section transitions with fills, live DSP graph
rewiring (LowPass, Reverb, Delay, sidechain Ducking), and rule-driven SFX pools.

                        Keyboard              Gamepad (PlayStation / Xbox)
  Mood 1-6              1..6, or Q / E        D-pad / L1, R1 / L3, R3
  Toggle LowPass muffle M                     Triangle / Y
  Toggle Cavern Reverb  R                     Square / X
  Toggle Echo Delay     D                     Share / View
  Fire SFX (ducked)     Space, Z, X, C, V     Cross/A, Circle/B, L2, R2

  cadence                      play live with sound
  cadence run SCRIPT FOLDER    run headlessly from a script";

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Failure> {
    let mut words = Vec::new();
    let mut frames = None;
    let mut args = std::env::args().skip(1);
    while let Some(word) = args.next() {
        match word.as_str() {
            "--frames" => {
                let v = args.next().ok_or("--frames needs a number")?;
                frames = Some(v.parse()?);
            }
            "--help" | "-h" => {
                println!("{HELP}");
                return Ok(());
            }
            _ => words.push(word),
        }
    }
    let config = Config {
        title: "Cadence — Winter Graph-Grammar Audio".into(),
        size: (1280, 720),
        frames,
        ..Config::default()
    };
    let refs: Vec<&str> = words.iter().map(String::as_str).collect();
    match refs[..] {
        [] => {
            println!("{HELP}");
            let game = Cadence::new(false)?;
            run_window(game, config).map_err(|e| e.to_string().into())
        }
        ["run", script, folder] => {
            let text = std::fs::read_to_string(script)?;
            let script = Script::parse(&text, &game::bindings()).map_err(|e| e.to_string())?;
            let mut game = Cadence::new(true)?;
            std::fs::create_dir_all(folder)?;
            run_script(&mut game, &script, Path::new(folder), &config)
                .map_err(|e| e.to_string())?;
            println!("{}", game.describe());
            Ok(())
        }
        _ => {
            println!("{HELP}");
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_control_has_a_gamepad_binding() {
        assert!(game::bindings().beyond_gamepads().is_empty());
    }

    #[test]
    fn scripted_adaptive_audio_playthrough() {
        let script_text = "\
            6   tap skirmish
            24  tap sfx_axe
            42  tap battle
            66  tap muffle
            192 tap muffle
            216 tap cavern
            228 tap sfx_ice
            264 tap boss
            540 tap victory
            620 end
        ";
        let script = Script::parse(script_text, &game::bindings()).unwrap();
        let mut game = Cadence::new(true).unwrap();
        let tmp = std::env::temp_dir().join("winter_cadence_test");
        let _ = std::fs::create_dir_all(&tmp);
        run_script(&mut game, &script, &tmp, &Config::default()).unwrap();
        let desc = game.describe();
        assert!(desc.contains("mood=VICTORY"), "{desc}");
        assert!(desc.contains("active_section=Victory"), "{desc}");
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
