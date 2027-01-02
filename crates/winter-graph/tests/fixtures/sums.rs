// Written by Winter from a program's rules.
use winter_graph::{Graph, NodeId, EdgeId, Value, compiled::*};

fn f_apart(g: &Graph, mut s0: NodeId, mut s1: NodeId) -> Option<f64> {
let n1 = of_node(g, s1);
let n0 = of_node(g, s0);
let mut s2: f64 = (double(at(n0?, 0)?)? - double(at(n1?, 0)?)?);
let mut s3: f64 = (double(at(n0?, 1)?)? - double(at(n1?, 1)?)?);
return Some(((s2 * s2) + (s3 * s3)).sqrt());
    None
}
fn f_fed(g: &Graph, mut s0: NodeId) -> Option<f64> {
let mut s1: f64 = f64::from((0i32));
for mut s2 in edges::<0>(g, s0, &[24], &[31])? {
let e2 = of_edge(g, s2);
if (double(at(e2?, 0)?)? < (0.1f64)) {
continue;
}
s1 = (s1 + double(at(e2?, 0)?)?);
if (s1 > f64::from((50i32))) {
break;
}
}
return Some(s1);
    None
}
fn f_tallest(g: &Graph, mut s0: NodeId) -> Option<Value> {
let mut s1: Value = Value::Null;
for mut s2 in adjacent::<2>(g, s0, &[24], &[14])? {
if ((*(&s1) == *(&Value::Null)) || (double(at(of_node(g, s2)?, 2)?)? > double(at(of_node(g, node(&s1)?)?, 2)?)?)) {
s1 = Value::Node(s2);
}
}
return Some(s1);
    None
}
fn p_0081039268532cbf(g: &Graph, f: &[Value]) -> Option<bool> {
    Some((class_of_node(g, node(at(f, 0)?)?) == 1u16))
}
fn p_0bfe21fdfb9127e3(g: &Graph, f: &[Value]) -> Option<Value> {
    Some(Value::Double((sin(f64::from(int(at(f, 0)?)?)) * f64::from((9i32)))))
}
fn p_13aba0511c8a17c2(w: &mut Work) {
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, Value::Double(((double(at(of_node(g, node(at(f, 0)?)?)?, 0)?)? + double(at(of_node(g, node(at(f, 1)?)?)?, 0)?)?) / f64::from((2i32)))))))() } { Some((n, v)) => w.put_node(n, 0, v), None => false }) && w.long(&[0]) { return; }
}
fn p_17c18d14daedbcb1(g: &Graph, f: &[Value]) -> Option<bool> {
    Some(among(class_of_node(g, node(at(f, 0)?)?), &[1]))
}
fn p_1ea6921e2ed2bb2e(w: &mut Work) {
match { let (g, f) = w.see(); (|| Some(Value::Int((0i32))))() } { Some(v) => w.put_global(0, v), None => if w.long(&[0]) { return; } }
match { let (g, f) = w.see(); (|| Some(Value::Double((0.25f64))))() } { Some(v) => w.put_global(1, v), None => if w.long(&[1]) { return; } }
}
fn p_1f31ad58bd6fd3cb(w: &mut Work) {
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, Value::Double((double(at(of_node(g, node(at(f, 0)?)?)?, 2)?)? - (0.1f64))))))() } { Some((n, v)) => w.put_node(n, 2, v), None => false }) && w.long(&[0]) { return; }
}
fn p_22966a4b7b563396(w: &mut Work) {
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, Value::Int((7i32).checked_div(int(at(of_node(g, node(at(f, 0)?)?)?, 3)?)?.wrapping_sub((2i32)))?))))() } { Some((n, v)) => w.put_node(n, 3, v), None => false }) && w.long(&[0]) { return; }
if w.long(&[1]) { return; }
}
fn p_2b8fcd83cd066b16(w: &mut Work) {
match { let (g, f) = w.see(); (|| Some(edges::<0>(g, node(at(f, 0)?)?, &[24], &[31])?.collect::<Vec<_>>()))() } { Some(all) => for s1 in all {
w.set(1, Value::Edge(s1));
if match { let (g, f) = w.see(); (|| Some((double(at(of_edge(g, s1)?, 0)?)? < (0.3f64))))() } { Some(t) => t, None => match w.long_truth(&[0, 0, 0]) { Some(t) => t, None => return } } {
if w.long(&[0, 0, 0, 0, 0]) { return; }
match { let (g, f) = w.see(); (|| Some(Value::Int(int(g.global(0))?.wrapping_add((100i32)))))() } { Some(v) => w.put_global(0, v), None => if w.long(&[0, 0, 0, 0, 1]) { return; } }
} else {
if !(match { let (g, f) = w.see(); (|| Some((s1, Value::Double((double(at(of_edge(g, s1)?, 0)?)? * (0.9f64))))))() } { Some((n, v)) => w.put_edge(n, 0, v), None => false }) && w.long(&[0, 0, 0, 1, 0]) { return; }
}
}, None => if w.long(&[0]) { return; } }
}
fn p_379effdd27486a9b(w: &mut Work) {
match { let (g, f) = w.see(); (|| Some(Value::Int(int(g.global(0))?.wrapping_add((1i32)))))() } { Some(v) => w.put_global(0, v), None => if w.long(&[0]) { return; } }
match { let (g, f) = w.see(); (|| Some(Value::Double(sin(f64::from(int(g.global(0))?)).abs())))() } { Some(v) => w.put_global(1, v), None => if w.long(&[1]) { return; } }
}
fn p_37fa58311e647f3f(g: &Graph, f: &[Value]) -> Option<Value> {
    Some(Value::Double(f64::from((2i32))))
}
fn p_3d3182b05b09dbed(w: &mut Work) {
let mut s1: f64;
match { let (g, f) = w.see(); (|| Some((f_fed(g, node(at(f, 0)?)?)? + double(g.global(1))?)))() } { Some(v) => { s1 = v; w.set(1, Value::Double(v)); }, None => { if w.long(&[0]) { return; }
s1 = match w.see().1.get(1).and_then(|v| Some(double(v)?)) { Some(v) => v, None => return w.refuse(1) };
} }
let mut s2: i32;
match { let (g, f) = w.see(); (|| Some((edges::<2>(g, node(at(f, 0)?)?, &[24], &[31])?.count() as i32)))() } { Some(v) => { s2 = v; w.set(2, Value::Int(v)); }, None => { if w.long(&[1]) { return; }
s2 = match w.see().1.get(2).and_then(|v| Some(int(v)?)) { Some(v) => v, None => return w.refuse(2) };
} }
if match { let (g, f) = w.see(); (|| Some((s1 > f64::from((1i32)))))() } { Some(t) => t, None => match w.long_truth(&[2]) { Some(t) => t, None => return } } {
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, Value::Double((double(at(of_node(g, node(at(f, 0)?)?)?, 2)?)? + (log(s1) * (0.1f64)))))))() } { Some((n, v)) => w.put_node(n, 2, v), None => false }) && w.long(&[2, 0, 0]) { return; }
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, Value::Int(int(at(of_node(g, node(at(f, 0)?)?)?, 3)?)?.wrapping_add(s2)))))() } { Some((n, v)) => w.put_node(n, 3, v), None => false }) && w.long(&[2, 0, 1]) { return; }
} else {
if match { let (g, f) = w.see(); (|| Some((int(at(of_node(g, node(at(f, 0)?)?)?, 3)?)? > (0i32))))() } { Some(t) => t, None => match w.long_truth(&[2, 1, 0]) { Some(t) => t, None => return } } {
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, Value::Int(int(at(of_node(g, node(at(f, 0)?)?)?, 3)?)?.wrapping_sub((1i32))))))() } { Some((n, v)) => w.put_node(n, 3, v), None => false }) && w.long(&[2, 1, 0, 0, 0]) { return; }
} else {
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, Value::Boolean(true))))() } { Some((n, v)) => w.put_node(n, 5, v), None => false }) && w.long(&[2, 1, 0, 1, 0]) { return; }
}
}
match { let (g, f) = w.see(); (|| Some(((1i32), s2)))() } { Some((from, to)) => for s3 in range(from, to) {
w.set(3, Value::Int(s3));
if match { let (g, f) = w.see(); (|| Some((s3 == (3i32))))() } { Some(t) => t, None => match w.long_truth(&[3, 0, 0]) { Some(t) => t, None => return } } {
break;
}
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, Value::Double((double(at(of_node(g, node(at(f, 0)?)?)?, 0)?)? + (f64::from(s3) * (0.01f64)))))))() } { Some((n, v)) => w.put_node(n, 0, v), None => false }) && w.long(&[3, 0, 1]) { return; }
}, None => if w.long(&[3]) { return; } }
let mut s4: i32;
match { let (g, f) = w.see(); (|| Some((0i32)))() } { Some(v) => { s4 = v; w.set(4, Value::Int(v)); }, None => { if w.long(&[4]) { return; }
s4 = match w.see().1.get(4).and_then(|v| Some(int(v)?)) { Some(v) => v, None => return w.refuse(4) };
} }
while match { let (g, f) = w.see(); (|| Some((s4 < (3i32))))() } { Some(t) => t, None => match w.long_truth(&[5]) { Some(t) => t, None => return } } {
match { let (g, f) = w.see(); (|| Some(s4.wrapping_add((1i32))))() } { Some(v) => { s4 = v; w.set(4, Value::Int(v)); }, None => { if w.long(&[5, 0, 0]) { return; }
s4 = match w.see().1.get(4).and_then(|v| Some(int(v)?)) { Some(v) => v, None => return w.refuse(4) };
} }
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, Value::Double((double(at(of_node(g, node(at(f, 0)?)?)?, 1)?)? * (0.99f64))))))() } { Some((n, v)) => w.put_node(n, 1, v), None => false }) && w.long(&[5, 0, 1]) { return; }
}
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, Value::Enum(0, (if (s1 > f64::from((2i32))) { (1i32) } else { item(at(of_node(g, node(at(f, 0)?)?)?, 4)?, 0)? })))))() } { Some((n, v)) => w.put_node(n, 4, v), None => false }) && w.long(&[6]) { return; }
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, f_tallest(g, node(at(f, 0)?)?)?)))() } { Some((n, v)) => w.put_node(n, 7, v), None => false }) && w.long(&[7]) { return; }
if match { let (g, f) = w.see(); (|| Some((size(at(of_node(g, node(at(f, 0)?)?)?, 6)?)? > (0i32))))() } { Some(t) => t, None => match w.long_truth(&[8]) { Some(t) => t, None => return } } {
if w.long(&[8, 0, 0]) { return; }
}
}
fn p_3fcedb53d880db3a(g: &Graph, f: &[Value]) -> Option<Value> {
    Some(Value::Double((cos((f64::from(int(at(f, 0)?)?) * (1.7f64))) * f64::from((9i32)))))
}
fn p_43693b7b675202b1(g: &Graph, f: &[Value]) -> Option<bool> {
    Some((double(at(of_node(g, node(at(of_node(g, node(at(f, 0)?)?)?, 7)?)?)?, 2)?)? > (1.2f64)))
}
fn p_475923d026ad553b(g: &Graph, f: &[Value]) -> Option<bool> {
    Some((item(at(of_node(g, node(at(f, 0)?)?)?, 4)?, 0)? != (2i32)))
}
fn p_49d6deb3f9e4d4fa(g: &Graph, f: &[Value]) -> Option<bool> {
    Some(((edges::<0>(g, node(at(f, 0)?)?, &[24], &[31])?.count() as i32) > (4i32)))
}
fn p_5319292426a20d04(g: &Graph, f: &[Value]) -> Option<Value> {
    Some(Value::Double((sin((f64::from(int(at(f, 0)?)?) * (2.3f64))) * f64::from((9i32)))))
}
fn p_60e1163a64a10693(g: &Graph, f: &[Value]) -> Option<Value> {
    Some(Value::Double(pow((0.9f64), f64::from(int(at(f, 0)?)?))))
}
fn p_68844b1351534251(w: &mut Work) {
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, Value::Double(double(at(of_node(g, node(at(f, 0)?)?)?, 0)?)?))))() } { Some((n, v)) => w.put_node(n, 0, v), None => false }) && w.long(&[0]) { return; }
}
fn p_69abdb9b88ca0b3c(g: &Graph, f: &[Value]) -> Option<bool> {
    Some((!truth(at(of_node(g, node(at(f, 0)?)?)?, 5)?)?))
}
fn p_72888e4747a68e66(w: &mut Work) {
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, Value::Boolean(false))))() } { Some((n, v)) => w.put_node(n, 5, v), None => false }) && w.long(&[0]) { return; }
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 1)?)?, Value::Boolean((!truth(at(of_node(g, node(at(f, 1)?)?)?, 0)?)?)))))() } { Some((n, v)) => w.put_node(n, 0, v), None => false }) && w.long(&[1]) { return; }
}
fn p_7e7224a23f0414ae(g: &Graph, f: &[Value]) -> Option<bool> {
    Some((truth(at(of_node(g, node(at(f, 1)?)?)?, 0)?)? == (int(g.global(0))?.checked_rem((2i32))? == (0i32))))
}
fn p_9db8d5b9d7c74286(w: &mut Work) {
if w.long(&[0]) { return; }
if w.long(&[1]) { return; }
if match { let (g, f) = w.see(); (|| Some((int(at(f, 0)?)?.checked_rem((3i32))? == (0i32))))() } { Some(t) => t, None => match w.long_truth(&[2]) { Some(t) => t, None => return } } {
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 1)?)?, at(f, 2)?.clone())))() } { Some((n, v)) => w.put_node(n, 7, v), None => false }) && w.long(&[2, 0, 0]) { return; }
}
}
fn p_a645c001c227906e(g: &Graph, f: &[Value]) -> Option<bool> {
    Some((double(at(of_node(g, node(at(f, 0)?)?)?, 2)?)? <= (double(at(of_node(g, node(at(f, 1)?)?)?, 2)?)? * (1.5f64))))
}
fn p_b1c8899f8335829b(g: &Graph, f: &[Value]) -> Option<Value> {
    Some(Value::Int(int(at(f, 0)?)?.checked_rem((7i32))?))
}
fn p_b62f7056433630b2(g: &Graph, f: &[Value]) -> Option<Value> {
    Some(Value::Double(f64::from(int(at(f, 0)?)?.checked_rem((9i32))?)))
}
fn p_ba1e25d167a86ac5(w: &mut Work) {
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, Value::Int((2i32)))))() } { Some((n, v)) => w.put_node(n, 3, v), None => false }) && w.long(&[0]) { return; }
}
fn p_c830bf787790ae5b(g: &Graph, f: &[Value]) -> Option<Value> {
    Some(Value::Double((f64::from((1i32)) + (f64::from(int(at(f, 0)?)?.checked_rem((5i32))?) / f64::from((4i32))))))
}
fn p_d9376e5867a5b1be(g: &Graph, f: &[Value]) -> Option<bool> {
    Some(truth(at(of_node(g, node(at(f, 0)?)?)?, 5)?)?)
}
fn p_dbd9236dc7b8aad4(g: &Graph, f: &[Value]) -> Option<bool> {
    Some((among(class_of_node(g, node(at(f, 1)?)?), &[7]) || (int(at(of_node(g, node(at(f, 1)?)?)?, 3)?)? != (3i32))))
}
fn p_e0a5deffe346d715(w: &mut Work) {
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, Value::Int((1i32).wrapping_sub((2i32).wrapping_mul((1i32).wrapping_neg()))))))() } { Some((n, v)) => w.put_node(n, 3, v), None => false }) && w.long(&[0]) { return; }
}
fn p_e2ea77845b06809b(w: &mut Work) {
if !(match { let (g, f) = w.see(); (|| Some((edge(at(f, 3)?)?, Value::Double(most((0.05f64), (f64::from((1i32)) / (f64::from((1i32)) + f_apart(g, node(at(f, 0)?)?, node(at(f, 1)?)?)?)))))))() } { Some((n, v)) => w.put_edge(n, 0, v), None => false }) && w.long(&[0]) { return; }
}
fn p_fd788eac14d9fa8a(g: &Graph, f: &[Value]) -> Option<bool> {
    Some((f_apart(g, node(at(f, 0)?)?, node(at(f, 1)?)?)? < (4.0f64)))
}

pub static COMPILED: Compiled = Compiled {
    rules: &["Plant", "Nudge", "Fence", "Reach", "Grow", "Prune", "Lean", "Wrong", "Divide", "Wake", "Day"],
    pieces: &[
        (0x0081039268532cbf, Piece::Truth(p_0081039268532cbf)),
        (0x0bfe21fdfb9127e3, Piece::Worth(p_0bfe21fdfb9127e3)),
        (0x13aba0511c8a17c2, Piece::Body(p_13aba0511c8a17c2)),
        (0x17c18d14daedbcb1, Piece::Truth(p_17c18d14daedbcb1)),
        (0x1ea6921e2ed2bb2e, Piece::Body(p_1ea6921e2ed2bb2e)),
        (0x1f31ad58bd6fd3cb, Piece::Body(p_1f31ad58bd6fd3cb)),
        (0x22966a4b7b563396, Piece::Body(p_22966a4b7b563396)),
        (0x2b8fcd83cd066b16, Piece::Body(p_2b8fcd83cd066b16)),
        (0x379effdd27486a9b, Piece::Body(p_379effdd27486a9b)),
        (0x37fa58311e647f3f, Piece::Worth(p_37fa58311e647f3f)),
        (0x3d3182b05b09dbed, Piece::Body(p_3d3182b05b09dbed)),
        (0x3fcedb53d880db3a, Piece::Worth(p_3fcedb53d880db3a)),
        (0x43693b7b675202b1, Piece::Truth(p_43693b7b675202b1)),
        (0x475923d026ad553b, Piece::Truth(p_475923d026ad553b)),
        (0x49d6deb3f9e4d4fa, Piece::Truth(p_49d6deb3f9e4d4fa)),
        (0x5319292426a20d04, Piece::Worth(p_5319292426a20d04)),
        (0x60e1163a64a10693, Piece::Worth(p_60e1163a64a10693)),
        (0x68844b1351534251, Piece::Body(p_68844b1351534251)),
        (0x69abdb9b88ca0b3c, Piece::Truth(p_69abdb9b88ca0b3c)),
        (0x72888e4747a68e66, Piece::Body(p_72888e4747a68e66)),
        (0x7e7224a23f0414ae, Piece::Truth(p_7e7224a23f0414ae)),
        (0x9db8d5b9d7c74286, Piece::Body(p_9db8d5b9d7c74286)),
        (0xa645c001c227906e, Piece::Truth(p_a645c001c227906e)),
        (0xb1c8899f8335829b, Piece::Worth(p_b1c8899f8335829b)),
        (0xb62f7056433630b2, Piece::Worth(p_b62f7056433630b2)),
        (0xba1e25d167a86ac5, Piece::Body(p_ba1e25d167a86ac5)),
        (0xc830bf787790ae5b, Piece::Worth(p_c830bf787790ae5b)),
        (0xd9376e5867a5b1be, Piece::Truth(p_d9376e5867a5b1be)),
        (0xdbd9236dc7b8aad4, Piece::Truth(p_dbd9236dc7b8aad4)),
        (0xe0a5deffe346d715, Piece::Body(p_e0a5deffe346d715)),
        (0xe2ea77845b06809b, Piece::Body(p_e2ea77845b06809b)),
        (0xfd788eac14d9fa8a, Piece::Truth(p_fd788eac14d9fa8a)),
    ],
};
