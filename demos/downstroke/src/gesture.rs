//! Tells what a stroke of the brush is.

use glam::{Vec2, vec2};
use winter::graph::NodeId;

use crate::world::{LAKE, World};

/// What a stroke is planted as.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Bamboo {
        place: NodeId,
        at: Vec2,
        want: i32,
        toward: f32,
    },
    Mountain(Vec<Vec2>),
    River {
        line: Vec<Vec2>,
        /// Which way it goes where the ground is level.
        way: f32,
    },
    Moon {
        at: Vec2,
        size: f32,
    },
    Stone {
        at: Vec2,
        size: f32,
        on: Option<NodeId>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Up,
    Jagged,
    Wave,
    Round,
}

impl Shape {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Bamboo { .. } => "bamboo",
            Self::Mountain(_) => "mountain",
            Self::River { .. } => "river",
            Self::Moon { .. } => "moon",
            Self::Stone { .. } => "stone",
        }
    }
}

/// How long a line is.
pub fn length(points: &[Vec2]) -> f32 {
    points.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// The four gestures. Only their overall shape matters, never how neatly they
/// are drawn: closed, upright, tall and jagged, or anything else.
pub fn kind(points: &[Vec2]) -> Option<Kind> {
    let long = length(points);
    if long < 1.2 {
        return None;
    }
    let (first, last) = (points[0], points[points.len() - 1]);
    let (lo, hi) = bounds(points);
    let size = hi - lo;
    let turned: f32 = (0..points.len())
        .map(|i| points[i].perp_dot(points[(i + 1) % points.len()]))
        .sum();
    let area = turned.abs() * 0.5;
    if first.distance(last) < size.max_element() * 0.5
        && size.min_element() > size.max_element() * 0.4
        && area > size.x * size.y * 0.45
    {
        return Some(Kind::Round);
    }
    let net = last - first;
    if net.y > long * 0.62 {
        return Some(Kind::Up);
    }
    if net.y < -long * 0.62 {
        return Some(Kind::Wave);
    }
    // How far it strays from the straight line between its ends.
    let trend = |p: &Vec2| {
        p.y - first.y - net.y * ((p.x - first.x) / net.x.abs().max(0.5) * net.x.signum())
    };
    let (low, high) = points
        .iter()
        .map(trend)
        .fold((0.0f32, 0.0f32), |(a, b), v| (a.min(v), b.max(v)));
    let tall = high - low;
    if tall > 1.5 && tall > size.x * 0.24 {
        Some(Kind::Jagged)
    } else {
        Some(Kind::Wave)
    }
}

fn bounds(points: &[Vec2]) -> (Vec2, Vec2) {
    let start = (Vec2::MAX, Vec2::MIN);
    points
        .iter()
        .fold(start, |(lo, hi), p| (lo.min(*p), hi.max(*p)))
}

/// What a stroke would become where it was drawn, and the ink it takes. If
/// nothing could, says why.
pub fn read(points: &[Vec2], world: &World) -> Result<(Shape, f32), &'static str> {
    let long = length(points);
    let first = *points.first().ok_or("")?;
    match kind(points).ok_or("")? {
        Kind::Up => {
            let net = points[points.len() - 1] - first;
            let brink = world.brink(first).filter(|b| b.1.distance(first) < 2.2);
            let floor = world.floor(first).filter(|f| (f.1 - first.y).abs() < 2.8);
            let (place, at) = floor
                .map(|(id, y)| (id, vec2(first.x, y)))
                .or(brink)
                .ok_or("bamboo needs ground to grow from")?;
            let lean = net.x / net.y;
            let toward = if lean.abs() > 0.35 {
                lean.signum()
            } else {
                0.0
            };
            let want = (6.0 + long * 0.8).clamp(8.0, 10.0) as i32;
            let shape = Shape::Bamboo {
                place,
                at,
                want,
                toward,
            };
            Ok((shape, 14.0 + long * 1.2))
        }
        Kind::Jagged => {
            let mut line = skyline(points);
            let ends = line.len() - 1;
            for (i, p) in line.iter_mut().enumerate() {
                let floor = world.floor(*p).map(|f| f.1);
                if i == 0 || i == ends {
                    let brink = world.brink(*p).filter(|b| b.1.distance(*p) < 2.6);
                    if let Some(y) = floor.filter(|y| (y - p.y).abs() < 3.8) {
                        p.y = y;
                    } else if let Some((_, at)) = brink {
                        *p = at;
                    }
                } else if let Some(y) = floor.filter(|y| (y - p.y).abs() < 3.8) {
                    p.y = p.y.max(y + 0.3);
                }
            }
            line.sort_by(|a, b| a.x.total_cmp(&b.x));
            Ok((Shape::Mountain(line), 10.0 + long.min(26.0) * 2.0))
        }
        Kind::Wave => {
            let count = (long / 1.1).ceil().clamp(2.0, 12.0) as usize;
            // Once it is near the ground, the ground says where it goes.
            let mut line = Vec::new();
            for p in spread(points, count) {
                match world.floor(p).filter(|f| (f.1 - p.y).abs() < 2.0) {
                    Some((_, y)) => {
                        line.push(vec2(p.x, y));
                        break;
                    }
                    None => line.push(p),
                }
            }
            let way = (points[points.len() - 1].x - first.x).signum();
            Ok((Shape::River { line, way }, 8.0 + long.min(20.0) * 1.3))
        }
        Kind::Round => {
            let (lo, hi) = bounds(points);
            let middle = (lo + hi) * 0.5;
            let size = (hi - lo).element_sum() * 0.25;
            let floor = world.floor(middle);
            let high = floor.map_or(LAKE.2, |f| f.1);
            if middle.y > 2.5 && middle.y > high + 2.2 {
                let size = size.clamp(0.8, 1.7);
                return Ok((Shape::Moon { at: middle, size }, 22.0));
            }
            let size = size.clamp(0.5, 1.1);
            if middle.x > LAKE.0 && middle.x < LAKE.1 {
                let at = vec2(middle.x, LAKE.2);
                return Ok((Shape::Stone { at, size, on: None }, 9.0));
            }
            let (ground, y) = floor
                .filter(|f| (f.1 - middle.y).abs() < 3.5)
                .ok_or("a stone needs something to rest on")?;
            let at = vec2(middle.x, y);
            let on = Some(ground);
            Ok((Shape::Stone { at, size, on }, 9.0))
        }
    }
}

/// Points at even distances along a line.
pub fn spread(points: &[Vec2], count: usize) -> Vec<Vec2> {
    let long = length(points).max(0.001);
    let mut all = Vec::with_capacity(count);
    let (mut i, mut passed) = (0, 0.0);
    for k in 0..count {
        let goal = long * k as f32 / (count - 1) as f32;
        while i + 2 < points.len() && passed + points[i].distance(points[i + 1]) < goal {
            passed += points[i].distance(points[i + 1]);
            i += 1;
        }
        let step = points[i].distance(points[i + 1]).max(0.0001);
        all.push(points[i].lerp(points[i + 1], ((goal - passed) / step).min(1.0)));
    }
    all
}

/// The line as seen from the side: its corners, one above each place.
fn skyline(points: &[Vec2]) -> Vec<Vec2> {
    let (lo, hi) = bounds(points);
    let bins = ((hi.x - lo.x) / 0.3).ceil().max(4.0) as usize;
    let mut tops = vec![f32::MIN; bins + 1];
    for p in spread(points, bins * 8) {
        let bin = ((p.x - lo.x) / (hi.x - lo.x).max(0.01) * bins as f32).round() as usize;
        tops[bin] = tops[bin].max(p.y);
    }
    let at = |i: usize| vec2(lo.x + (hi.x - lo.x) * i as f32 / bins as f32, tops[i]);
    let all: Vec<Vec2> = (0..=bins).filter(|&i| tops[i] > f32::MIN).map(at).collect();
    let mut keep = vec![all[0]];
    corners(&all, &mut keep);
    keep
}

/// Leaves out points that the rest of the line passes close to.
fn corners(line: &[Vec2], into: &mut Vec<Vec2>) {
    let (a, b) = (line[0], line[line.len() - 1]);
    let way = (b - a).normalize_or(Vec2::X);
    let off = |p: &Vec2| (*p - a).perp_dot(way).abs();
    let inner = 1..line.len() - 1;
    let far = inner.max_by(|&i, &j| off(&line[i]).total_cmp(&off(&line[j])));
    match far.filter(|&i| off(&line[i]) > 0.4) {
        Some(i) => {
            corners(&line[..=i], into);
            corners(&line[i..], into);
        }
        None => into.push(b),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(count: usize, at: impl Fn(f32) -> Vec2) -> Vec<Vec2> {
        (0..=count).map(|i| at(i as f32 / count as f32)).collect()
    }

    #[test]
    fn gestures_are_told_apart_however_untidy() {
        for scale in [0.8, 1.0, 1.5] {
            for shake in [0.0, 0.12] {
                for side in [-1.0, 1.0] {
                    let wobble = |t: f32| vec2((t * 41.0).sin(), (t * 57.0).cos()) * shake;
                    let check = |expected, at: &dyn Fn(f32) -> Vec2| {
                        let points = line(60, |t| (at(t) * vec2(side, 1.0) + wobble(t)) * scale);
                        assert_eq!(kind(&points), Some(expected), "{scale} {shake} {side}");
                    };
                    check(Kind::Up, &|t| vec2(t * t * 0.8, t * 4.0));
                    check(Kind::Wave, &|t| vec2(t * 0.5, -t * 4.0));
                    check(Kind::Wave, &|t| vec2(t * 7.0, (t * 14.0).sin() * 0.4 - t));
                    let saw = |t: f32| ((t * 2.0).fract() - 0.5).abs() * -5.0 + 2.5;
                    check(Kind::Jagged, &|t| vec2(t * 7.0, saw(t)));
                    check(Kind::Jagged, &|t| {
                        vec2(t * 5.0, 3.0 - (t - 0.5).abs() * 6.0)
                    });
                    // Not quite closed.
                    check(Kind::Round, &|t| Vec2::from_angle(t * 5.6) * vec2(1.4, 1.1));
                }
            }
        }
        assert_eq!(kind(&line(9, |t| vec2(t, 0.0))), None);
    }
}
