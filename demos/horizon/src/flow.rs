//! The world on a thread of its own, a little ahead of what is shown.

use std::{
    sync::mpsc::{self, Receiver, Sender},
    thread,
};

use winter::graph::Value;

use crate::world::{Failure, Frame, Start, World};

enum Order {
    Tick,
    Act(&'static str, Vec<Value>),
    Wake,
    GoBack,
}

pub struct Flow {
    orders: Sender<Order>,
    frames: Receiver<Frame>,
    /// Ticks asked for and not yet taken.
    owed: u32,
}

impl Flow {
    pub fn new() -> Result<(Self, Start), Failure> {
        let (mut world, start) = World::new()?;
        let (orders, ordered) = mpsc::channel();
        let (done, frames) = mpsc::channel();
        thread::Builder::new().name("world".into()).spawn(move || {
            for order in ordered {
                match order {
                    Order::Tick => {
                        if done.send(world.advance()).is_err() {
                            return;
                        }
                    }
                    Order::Act(rule, on) => world.apply_to_land(rule, &on),
                    Order::Wake => world.wake(),
                    Order::GoBack => world.go_back(),
                }
            }
        })?;
        let flow = Self {
            orders,
            frames,
            owed: 0,
        };
        Ok((flow, start))
    }

    fn order(&self, order: Order) {
        self.orders.send(order).expect("the world is still there");
    }

    pub fn ask(&mut self) {
        self.order(Order::Tick);
        self.owed += 1;
    }

    /// The next tick that was asked for, waiting for it if need be.
    pub fn take(&mut self) -> Frame {
        self.owed -= 1;
        self.frames.recv().expect("the world is still there")
    }

    pub fn act(&self, rule: &'static str, on: Vec<Value>) {
        self.order(Order::Act(rule, on));
    }

    pub fn wake(&self) {
        self.order(Order::Wake);
    }

    pub fn go_back(&mut self) {
        while self.owed > 0 {
            self.take();
        }
        self.order(Order::GoBack);
    }
}
