//! A pawn on a board: about the least that can be called a game.
//!
//!   cargo run                       play in a window: W A S D or a D-pad
//!   cargo run -- run SCRIPT FOLDER  play a script, saving its pictures in a folder

use std::{path::Path, sync::Arc};

use glam::{Mat4, Vec3};
use winter::{
    app::{
        Bindings, Button, Config, Game, KeyCode, PadButton, Script, Tick, run_script, run_window,
    },
    graph::{Engine, Graph, NodeId, Program, Value, syntax},
    render::{Camera, Instance, Mesh, MeshId, Scene, Settings},
};

const RULES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/rules/board.grg");
const STEPS: [(&str, i32, i32); 4] = [
    ("up", 0, -1),
    ("down", 0, 1),
    ("left", -1, 0),
    ("right", 1, 0),
];

type Failure = Box<dyn std::error::Error + Send + Sync>;

struct Board {
    graph: Graph,
    engine: Engine,
    you: NodeId,
    scene: Scene,
    cube: MeshId,
    /// Where the pawn is shown: at the last tick, and at this one.
    pawn: [Vec3; 2],
}

impl Board {
    fn new() -> Result<Self, Failure> {
        let program = Arc::new(Program::new(&syntax::load(RULES)?)?);
        let mut graph = program.new_graph();
        let mut engine = Engine::new(program);
        let made = engine
            .apply(&mut graph, "Begin", &[])?
            .ok_or("nothing began")?;
        let Value::Node(you) = made[0] else {
            return Err("Begin returns a node".into());
        };
        let mut scene = Scene::default();
        let cube = scene.add_mesh(Mesh::cube());
        Ok(Self {
            graph,
            engine,
            you,
            scene,
            cube,
            pawn: [Vec3::ZERO; 2],
        })
    }

    /// The square the pawn is on, as the graph has it.
    fn square(&self) -> [i32; 2] {
        let class = self.graph.node_class(self.you);
        ["x", "z"].map(|name| {
            let slot = self.graph.model().nodes[class]
                .slot(name)
                .expect("You has it");
            match self.graph.node_value(self.you, slot) {
                Value::Int(n) => *n,
                other => panic!("{name} is {other:?}"),
            }
        })
    }

    fn describe(&self) -> String {
        let [x, z] = self.square();
        format!("on square {x}, {z}")
    }
}

fn bindings() -> Bindings {
    let (key, pad) = (Button::Key, Button::Pad);
    Bindings::default()
        .action("up", &[key(KeyCode::KeyW), pad(PadButton::DPadUp)])
        .action("down", &[key(KeyCode::KeyS), pad(PadButton::DPadDown)])
        .action("left", &[key(KeyCode::KeyA), pad(PadButton::DPadLeft)])
        .action("right", &[key(KeyCode::KeyD), pad(PadButton::DPadRight)])
}

impl Game for Board {
    fn bindings(&self) -> Bindings {
        bindings()
    }

    fn tick(&mut self, tick: &Tick) {
        for (name, dx, dz) in STEPS {
            if tick.input.pressed(name) {
                let step = [self.you.into(), dx.into(), dz.into()];
                self.engine
                    .apply(&mut self.graph, "Step", &step)
                    .expect("Step runs");
            }
        }
        let [x, z] = self.square();
        let goal = Vec3::new(x as f32, 0.0, z as f32);
        self.pawn[0] = self.pawn[1];
        self.pawn[1] += (goal - self.pawn[1]) * (1.0 - (-20.0 * tick.seconds).exp());
    }

    fn view(&mut self, blend: f32) -> (&Scene, Camera) {
        let at = self.pawn[0].lerp(self.pawn[1], blend);
        let place =
            |size: Vec3, middle: Vec3| Mat4::from_translation(middle) * Mat4::from_scale(size);
        let floor = place(Vec3::new(7.0, 0.2, 7.0), Vec3::Y * -0.1);
        let pawn = place(Vec3::new(0.6, 1.0, 0.6), at + Vec3::Y * 0.5);
        self.scene.instances = vec![
            Instance {
                color: Vec3::new(0.8, 0.75, 0.6),
                ..Instance::new(self.cube, floor, 1)
            },
            Instance {
                color: Vec3::new(0.7, 0.1, 0.1),
                ..Instance::new(self.cube, pawn, 2)
            },
        ];
        (
            &self.scene,
            Camera::new(Vec3::new(0.0, 6.0, 6.5), Vec3::ZERO),
        )
    }
}

fn main() -> Result<(), Failure> {
    let config = Config {
        title: "Board".into(),
        size: (1280, 720),
        render: Settings {
            finish: Some(include_str!("look.wgsl")),
            ..Settings::default()
        },
        ..Config::default()
    };
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words[..] {
        [] => run_window(Board::new()?, config).map_err(|e| e.to_string().into()),
        ["run", script, folder] => {
            let script = std::fs::read_to_string(script)?;
            let script = Script::parse(&script, &bindings()).map_err(|e| e.to_string())?;
            let mut game = Board::new()?;
            std::fs::create_dir_all(folder)?;
            run_script(&mut game, &script, Path::new(folder), &config)
                .map_err(|e| e.to_string())?;
            println!("{}", game.describe());
            Ok(())
        }
        _ => Err("either no words, or: run SCRIPT FOLDER".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(script: &str) -> Board {
        let mut game = Board::new().unwrap();
        let script = Script::parse(script, &bindings()).unwrap();
        run_script(&mut game, &script, Path::new("."), &Config::default()).unwrap();
        game
    }

    #[test]
    fn everything_can_be_done_with_a_gamepad() {
        assert!(bindings().beyond_gamepads().is_empty());
    }

    #[test]
    fn the_board_has_an_edge() {
        let taps: String = (1..9).map(|i| format!("{i} tap right\n")).collect();
        assert_eq!(play(&format!("{taps}20 end")).square(), [3, 0]);
    }
}
