//! A small graph to test the mixer with. Not every test file uses all of it.
#![allow(dead_code)]

use std::{f32::consts::TAU, sync::Arc};

use winter_audio::{Audio, Clip, Conductor, SCHEMA};
use winter_graph::{Graph, NodeId, Program, Value, syntax};

pub const SR: u32 = 48_000;

/// An audio graph with a mixer, and short ways to change it.
pub struct Rig {
    pub graph: Graph,
    pub audio: Arc<Audio>,
    pub conductor: Conductor,
    pub master: NodeId,
    pub music: NodeId,
    pub clock: NodeId,
}

impl Rig {
    pub fn new(bpm: f64) -> Self {
        let rules = syntax::parse(&[("a.grg", "#using \"audio.gm\"\n"), ("audio.gm", SCHEMA)]);
        let mut graph = Program::new(&rules.unwrap()).unwrap().new_graph();
        let audio = Audio::new(SR);
        let conductor = Conductor::new(&graph, audio.clone());
        let [master, music, clock] = ["Master", "Bus", "SyncGroup"]
            .map(|c| graph.add_node(graph.model().nodes.find(c).unwrap()));
        let mut rig = Self {
            graph,
            audio,
            conductor,
            master,
            music,
            clock,
        };
        rig.set(music, "name", "music");
        rig.set(clock, "bpm", bpm);
        rig.link(music, "Feeds", master);
        rig
    }

    pub fn node(&mut self, class: &str) -> NodeId {
        let class = self.graph.model().nodes.find(class).unwrap();
        self.graph.add_node(class)
    }

    pub fn link(&mut self, from: NodeId, class: &str, to: NodeId) -> winter_graph::EdgeId {
        let class = self.graph.model().edges.find(class).unwrap();
        self.graph.add_edge(class, from, to)
    }

    pub fn unlink(&mut self, from: NodeId, class: &str) {
        let class = self.graph.model().edges.find(class).unwrap();
        let gone: Vec<_> = (self.graph.outgoing(from))
            .filter(|&e| self.graph.edge_class(e) == class)
            .collect();
        for e in gone {
            self.graph.delete_edge(e);
        }
    }

    pub fn target(&self, from: NodeId, class: &str) -> Option<NodeId> {
        let class = self.graph.model().edges.find(class).unwrap();
        (self
            .graph
            .outgoing(from)
            .find(|&e| self.graph.edge_class(e) == class))
        .map(|e| self.graph.target(e))
    }

    pub fn set(&mut self, node: NodeId, name: &str, value: impl Into<Value>) {
        let slot = self.graph.model().nodes[self.graph.node_class(node)]
            .slot(name)
            .unwrap();
        *self.graph.node_value_mut(node, slot) = value.into();
    }

    pub fn number(&self, node: NodeId, name: &str) -> f64 {
        let slot = self.graph.model().nodes[self.graph.node_class(node)]
            .slot(name)
            .unwrap();
        match *self.graph.node_value(node, slot) {
            Value::Double(x) => x,
            Value::Int(x) => x.into(),
            _ => panic!("not a number"),
        }
    }

    pub fn quantize(&self, name: &str) -> Value {
        let model = self.graph.model();
        let i = model.find_enum("Quantize").unwrap();
        let items = &model.enums[i as usize].items;
        Value::Enum(i, items.iter().find(|(n, _)| n == name).unwrap().1)
    }

    /// A stem at full volume on the music bus.
    pub fn stem(&mut self, clip: &str, section: Option<NodeId>) -> NodeId {
        let stem = self.node("Stem");
        self.set(stem, "clip", clip);
        self.set(stem, "target", 1.0);
        self.link(stem, "Feeds", self.music);
        self.link(stem, "SyncedTo", self.clock);
        if let Some(section) = section {
            self.link(stem, "InSection", section);
        }
        stem
    }

    pub fn section(&mut self, bars: i32, bpm: f64) -> NodeId {
        let section = self.node("Section");
        self.set(section, "bars", bars);
        self.set(section, "bpm", bpm);
        section
    }

    pub fn clip(&self, name: &str, samples: &[f32]) {
        self.audio
            .register_clip(name, Arc::new(Clip::from_mono(SR, samples)));
    }

    /// Renders in ticks of a sixtieth, and returns the left side without the mixer's latency.
    pub fn play(&mut self, seconds: f64) -> Vec<f32> {
        let ticks = (seconds * 60.0).round() as usize;
        let mut sound = Vec::new();
        for _ in 0..ticks {
            let part = self.conductor.sync_headless(&mut self.graph, 1.0 / 60.0);
            sound.extend(part.chunks(2).map(|s| s[0]));
        }
        sound
    }
}

/// A sine whose waves fit a whole number of times into the clip, so that its loop has no seam.
pub fn sine(waves: usize, frames: usize, gain: f32) -> Vec<f32> {
    (0..frames)
        .map(|i| (TAU * (waves * i % frames) as f32 / frames as f32).sin() * gain)
        .collect()
}

/// One frame at full scale, and then silence.
pub fn click(frames: usize, gain: f32) -> Vec<f32> {
    let mut samples = vec![0.0; frames];
    samples[0] = gain;
    samples
}

/// The frames at which something louder than `gain` sounds.
pub fn hits(sound: &[f32], gain: f32) -> Vec<usize> {
    (0..sound.len())
        .filter(|&i| sound[i].abs() > gain)
        .collect()
}

/// The largest step from one frame to the next.
pub fn largest_step(sound: &[f32]) -> f32 {
    sound
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max)
}

pub fn peak(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |p, s| p.max(s.abs()))
}
