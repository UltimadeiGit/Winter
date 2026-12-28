# Cadence

An interactive playground for `winter::audio`, where a GrGen graph grammar controls both
musical form and live DSP signal routing.

## Running

```sh
cargo run --release -p cadence
```

## Controls

| Action | Keyboard | Gamepad |
|---|---|---|
| Moods: Calm / Skirmish / Battle / Boss / Shop / Victory | `1`–`6` or `Q` / `E` | D-pad / `L1`, `R1` / `L3`, `R3` |
| Splice/remove `LowPass` muffle onto music bus | `M` | Triangle / Y |
| Splice/remove `Reverb` onto SFX bus | `R` | Square / X |
| Splice/remove `Delay` onto master | `D` | Share / View |
| Fire SFX pools (sidechain-ducking the music bus) | `Space`, `Z`, `X`, `C`, `V` | Cross / Circle / L2 / R2 |

## Sounds

All of it is made by code, and free to use (CC0 1.0). `tools/sounds.py` makes the effects in `assets/sfx`.
The music in `assets/synth_suite` was synthesised as well, but the script that did it is not here.
It is mono at 32 kHz, to keep the repository small. Winter resamples it when it loads.
