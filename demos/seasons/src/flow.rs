//! Two copies of the world, each on a thread of its own: one is the present, and
//! the other keeps half a year ahead of it.
//!
//! The one ahead starts as a copy of the present and hurries. Once there, it
//! moves on in step, so it stays a true forecast for as long as nobody
//! interferes. When the player does, it starts over from the new present.

use std::{
    sync::mpsc::{self, Receiver, Sender, TryRecvError},
    thread,
};

use winter::graph::{NodeId, Value};

use crate::{
    look::{Look, Shapes},
    world::{TICK, World},
};

/// How many ticks go by before the forecast starts over regardless, as walking
/// around changes the ground too.
const REFRESH: u32 = 600;

enum Order {
    /// Lets one tick pass, with the player standing here.
    Tick(Option<NodeId>),
    /// Applies one of the player's rules.
    Act(&'static str, Vec<Value>),
    /// Whether to include the graph itself from now on.
    ShowGraph(bool),
}

enum Ahead {
    StartFrom(Box<World>),
    Tick,
}

pub struct Flow {
    orders: Sender<Order>,
    present: Receiver<Look>,
    future: Receiver<Look>,
}

impl Flow {
    pub fn new(world: World, shapes: Shapes, year: f64) -> Self {
        let (orders, ordered) = mpsc::channel();
        let (to_player, present) = mpsc::channel();
        let (to_mirror, future) = mpsc::channel();
        let (to_ahead, ahead) = mpsc::channel();
        let ticks = (year * 0.5 / TICK) as u32;
        spawn("future", move || {
            look_ahead(&ahead, &to_mirror, shapes, ticks)
        });
        spawn("present", move || {
            live(world, &ordered, &to_player, &to_ahead, shapes);
        });
        Self {
            orders,
            present,
            future,
        }
    }

    pub fn tick(&self, standing: Option<NodeId>) {
        self.order(Order::Tick(standing));
    }

    pub fn act(&self, rule: &'static str, on: Vec<Value>) {
        self.order(Order::Act(rule, on));
    }

    pub fn show_graph(&self, show: bool) {
        self.order(Order::ShowGraph(show));
    }

    fn order(&self, order: Order) {
        self.orders.send(order).expect("the present never stops");
    }

    /// The world after the last tick asked for, once it is ready.
    pub fn present(&self, wait: bool) -> Option<Look> {
        if wait {
            return Some(self.present.recv().expect("the present never stops"));
        }
        ready(&self.present)
    }

    /// The latest forecast, if there is a new one.
    pub fn future(&self, wait: bool) -> Option<Look> {
        let mut last = wait.then(|| self.future.recv().expect("the future never stops"));
        while let Some(newer) = ready(&self.future) {
            last = Some(newer);
        }
        last
    }
}

fn ready(looks: &Receiver<Look>) -> Option<Look> {
    match looks.try_recv() {
        Ok(look) => Some(look),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => panic!("a rule failed, as shown above"),
    }
}

fn spawn(name: &str, work: impl FnOnce() + Send + 'static) {
    thread::Builder::new()
        .name(name.into())
        // Recursive patterns need more than a thread usually gets.
        .stack_size(64 << 20)
        .spawn(work)
        .expect("threads can be started");
}

/// Both of these end when the other side of a channel is gone.
fn live(
    mut world: World,
    orders: &Receiver<Order>,
    looks: &Sender<Look>,
    ahead: &Sender<Ahead>,
    shapes: Shapes,
) {
    let mut with_web = false;
    let mut stood = world.standing();
    let mut since = REFRESH;
    for order in orders {
        match order {
            Order::Act(rule, on) => {
                if world.act(rule, &on).expect("the player's rules work") {
                    since = REFRESH;
                }
            }
            Order::ShowGraph(show) => with_web = show,
            Order::Tick(standing) => {
                if standing != stood {
                    match standing {
                        Some(plot) => {
                            world
                                .act("Stand", &[plot.into()])
                                .expect("the player's rules work");
                        }
                        None => world.leave(),
                    }
                    stood = standing;
                }
                world.tick().expect("the rules work");
                since += 1;
                let next = if since > REFRESH {
                    since = 0;
                    Ahead::StartFrom(Box::new(world.split()))
                } else {
                    Ahead::Tick
                };
                if ahead.send(next).is_err()
                    || looks.send(Look::new(&world, &shapes, with_web)).is_err()
                {
                    return;
                }
            }
        }
    }
}

fn look_ahead(orders: &Receiver<Ahead>, looks: &Sender<Look>, shapes: Shapes, ticks: u32) {
    let mut world: Option<Box<World>> = None;
    let mut behind = 0;
    loop {
        // Only waits when there is nothing left to catch up on.
        let order = if behind == 0 {
            match orders.recv() {
                Ok(order) => Some(order),
                Err(_) => return,
            }
        } else {
            match orders.try_recv() {
                Ok(order) => Some(order),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => return,
            }
        };
        match order {
            Some(Ahead::StartFrom(mut start)) => {
                start.leave();
                world = Some(start);
                behind = ticks;
            }
            Some(Ahead::Tick) => behind += 1,
            None => {
                let world = world.as_mut().expect("it starts with one");
                world.tick().expect("the rules work");
                behind -= 1;
                if behind == 0 && looks.send(Look::new(world, &shapes, false)).is_err() {
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_forecast_comes_true() {
        let mut world = World::new(60.0).unwrap();
        world.leave();
        let shapes = Shapes::new(&mut winter::render::Scene::default());
        let flow = Flow::new(world.split(), shapes, 60.0);
        flow.tick(None);
        let forecast = flow.future(true).unwrap();
        for _ in 0..301 {
            world.tick().unwrap();
        }
        let real = Look::new(&world, &shapes, false);
        assert_eq!(forecast.year, real.year);
        assert_eq!(forecast.ground.vertices, real.ground.vertices);
        assert_eq!(forecast.instances.len(), real.instances.len());
        for (a, b) in forecast.instances.iter().zip(&real.instances) {
            assert_eq!(a.transform, b.transform);
        }
    }

    #[test]
    fn whoever_stands_nowhere_treads_on_nothing() {
        let world = World::new(60.0).unwrap();
        assert!(world.standing().is_some());
        let shapes = Shapes::new(&mut winter::render::Scene::default());
        let (orders, ordered) = mpsc::channel();
        let (to_player, _present) = mpsc::channel();
        let (to_ahead, ahead) = mpsc::channel();
        orders.send(Order::Tick(None)).unwrap();
        drop(orders);
        live(world, &ordered, &to_player, &to_ahead, shapes);
        let Ok(Ahead::StartFrom(copy)) = ahead.recv() else {
            panic!("the forecast begins with the first tick");
        };
        assert_eq!(copy.standing(), None);
    }
}
