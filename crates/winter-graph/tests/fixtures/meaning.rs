// Written by Winter from a program's rules.
use winter_graph::{Graph, NodeId, EdgeId, Value, compiled::*};

fn p_009427f19466e757(w: &mut Work) {
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, Value::Int(int(at(of_node(g, node(at(f, 0)?)?)?, 0)?)?.wrapping_add(int(at(of_node(g, node(at(f, 3)?)?)?, 0)?)?.wrapping_mul((100i32)))))))() } { Some((n, v)) => w.put_node(n, 0, v), None => false }) && w.long(&[0]) { return; }
}
fn p_13f9d59159916572(g: &Graph, f: &[Value]) -> Option<bool> {
    Some((int(at(of_node(g, node(at(f, 0)?)?)?, 0)?)? == (1i32).wrapping_neg()))
}
fn p_3222fea74f3491cf(w: &mut Work) {
match { let (g, f) = w.see(); (|| Some(Value::Int((0i32))))() } { Some(v) => w.put_global(0, v), None => if w.long(&[0]) { return; } }
}
fn p_36c8f50d67889549(w: &mut Work) {
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 2)?)?, Value::Int(int(in_array(at(f, 1)?, (0i32))?)?.wrapping_add((10i32))))))() } { Some((n, v)) => w.put_node(n, 0, v), None => false }) && w.long(&[0]) { return; }
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 2)?)?, Value::Int(int(at(of_node(g, node(at(f, 2)?)?)?, 8)?)?.wrapping_add(int(in_array(at(f, 1)?, (7i32))?)?)))))() } { Some((n, v)) => w.put_node(n, 8, v), None => false }) && w.long(&[1]) { return; }
}
fn p_71b6f95ff80e315e(g: &Graph, f: &[Value]) -> Option<bool> {
    Some((class_of_node(g, node(at(f, 0)?)?) == 2u16))
}
fn p_7a8cb518b1f999f6(w: &mut Work) {
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 1)?)?, Value::Int(int(at(of_node(g, node(at(f, 1)?)?)?, 0)?)?.wrapping_add((50i32))))))() } { Some((n, v)) => w.put_node(n, 0, v), None => false }) && w.long(&[0]) { return; }
}
fn p_8a1e1ada16eb7e11(w: &mut Work) {
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, Value::Int(int(at(of_node(g, node(at(f, 0)?)?)?, 0)?)?.wrapping_add(int(at(of_node(g, node(at(f, 1)?)?)?, 0)?)?)))))() } { Some((n, v)) => w.put_node(n, 0, v), None => false }) && w.long(&[0]) { return; }
}
fn p_962c3199538ea52d(g: &Graph, f: &[Value]) -> Option<bool> {
    Some((int(at(of_node(g, node(at(f, 0)?)?)?, 0)?)? == (2i32)))
}
fn p_9753f64c9ae05cba(w: &mut Work) {
if !(match { let (g, f) = w.see(); (|| Some((edge(at(f, 2)?)?, Value::Int(int(at(of_edge(g, edge(at(f, 2)?)?)?, 0)?)?.wrapping_add((100i32))))))() } { Some((n, v)) => w.put_edge(n, 0, v), None => false }) && w.long(&[0]) { return; }
}
fn p_97743e465dc8bbf0(g: &Graph, f: &[Value]) -> Option<bool> {
    Some((int(at(of_node(g, node(at(f, 0)?)?)?, 0)?)? > (1000i32)))
}
fn p_b214c3f078891572(w: &mut Work) {
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, Value::Int(int(at(of_node(g, node(at(f, 0)?)?)?, 0)?)?.wrapping_add((1i32))))))() } { Some((n, v)) => w.put_node(n, 0, v), None => false }) && w.long(&[0]) { return; }
if !(match { let (g, f) = w.see(); let n0 = at(f, 0).and_then(node).and_then(|i| of_node(g, i)); (|| Some((node(at(f, 0)?)?, Value::Int(int(at(n0?, 0)?)?.wrapping_add(int(at(n0?, 7)?)?)))))() } { Some((n, v)) => w.put_node(n, 7, v), None => false }) && w.long(&[1]) { return; }
if w.long(&[2]) { return; }
if w.long(&[3]) { return; }
if w.long(&[4]) { return; }
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, Value::Enum(0, (5i32)))))() } { Some((n, v)) => w.put_node(n, 4, v), None => false }) && w.long(&[5]) { return; }
if !(match { let (g, f) = w.see(); let n0 = at(f, 0).and_then(node).and_then(|i| of_node(g, i)); (|| Some((node(at(f, 0)?)?, Value::Boolean(((int(at(n0?, 0)?)? > (5i32)) && (!(int(at(n0?, 7)?)? == (0i32))))))))() } { Some((n, v)) => w.put_node(n, 3, v), None => false }) && w.long(&[6]) { return; }
if w.long(&[7]) { return; }
if w.long(&[8]) { return; }
if w.long(&[9]) { return; }
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 0)?)?, at(f, 3)?.clone())))() } { Some((n, v)) => w.put_node(n, 6, v), None => false }) && w.long(&[10]) { return; }
match { let (g, f) = w.see(); (|| Some(Value::Int((0i32))))() } { Some(v) => w.put_global(0, v), None => if w.long(&[11]) { return; } }
if w.long(&[12]) { return; }
if w.long(&[13]) { return; }
match { let (g, f) = w.see(); (|| Some(g.global(1).clone()))() } { Some(v) => w.set(5, v), None => if w.long(&[14]) { return; } }
if w.long(&[15]) { return; }
while match { let (g, f) = w.see(); (|| Some((int(g.global(0))? < (100i32))))() } { Some(t) => t, None => match w.long_truth(&[16]) { Some(t) => t, None => return } } {
match { let (g, f) = w.see(); (|| Some(Value::Int(int(g.global(0))?.wrapping_mul((2i32)))))() } { Some(v) => w.put_global(0, v), None => if w.long(&[16, 0, 0]) { return; } }
}
}
fn p_c29f7ed3626e8fd3(g: &Graph, f: &[Value]) -> Option<bool> {
    Some(among(class_of_node(g, node(at(f, 0)?)?), &[12]))
}
fn p_cb095e972912f8c6(g: &Graph, f: &[Value]) -> Option<bool> {
    Some((int(at(of_node(g, node(at(f, 0)?)?)?, 0)?)? == (1i32)))
}
fn p_d27b8721c6cb0fe4(g: &Graph, f: &[Value]) -> Option<bool> {
    Some((int(at(of_node(g, node(at(f, 0)?)?)?, 0)?)? == (1000i32)))
}
fn p_d59449bac9b5e6e5(w: &mut Work) {
match { let (g, f) = w.see(); (|| Some(Value::Int(int(g.global(0))?.wrapping_add((1i32)))))() } { Some(v) => w.put_global(0, v), None => if w.long(&[0]) { return; } }
}
fn p_eb4c95ebe72239b9(w: &mut Work) {
match { let (g, f) = w.see(); (|| Some(Value::Int(size(at(f, 1)?)?)))() } { Some(v) => w.put_global(0, v), None => if w.long(&[0]) { return; } }
}
fn p_fb7099078794fb05(w: &mut Work) {
if !(match { let (g, f) = w.see(); (|| Some((node(at(f, 4)?)?, Value::Int(int(in_array(at(f, 2)?, (0i32))?)?.wrapping_mul((100i32)).wrapping_add(int(in_array(at(f, 3)?, (0i32))?)?)))))() } { Some((n, v)) => w.put_node(n, 0, v), None => false }) && w.long(&[0]) { return; }
}

pub static COMPILED: Compiled = Compiled {
    rules: &["Basics", "Count", "CountHom", "CountPairs", "CountUndirected", "CountEither", "CountNot", "CountHas", "CountType", "Zero", "Retype", "Merge", "Turn", "Copy", "Total", "Gather", "Least", "First", "Fail", "Walk"],
    pieces: &[
        (0x009427f19466e757, Piece::Body(p_009427f19466e757)),
        (0x13f9d59159916572, Piece::Truth(p_13f9d59159916572)),
        (0x3222fea74f3491cf, Piece::Body(p_3222fea74f3491cf)),
        (0x36c8f50d67889549, Piece::Body(p_36c8f50d67889549)),
        (0x71b6f95ff80e315e, Piece::Truth(p_71b6f95ff80e315e)),
        (0x7a8cb518b1f999f6, Piece::Body(p_7a8cb518b1f999f6)),
        (0x8a1e1ada16eb7e11, Piece::Body(p_8a1e1ada16eb7e11)),
        (0x962c3199538ea52d, Piece::Truth(p_962c3199538ea52d)),
        (0x9753f64c9ae05cba, Piece::Body(p_9753f64c9ae05cba)),
        (0x97743e465dc8bbf0, Piece::Truth(p_97743e465dc8bbf0)),
        (0xb214c3f078891572, Piece::Body(p_b214c3f078891572)),
        (0xc29f7ed3626e8fd3, Piece::Truth(p_c29f7ed3626e8fd3)),
        (0xcb095e972912f8c6, Piece::Truth(p_cb095e972912f8c6)),
        (0xd27b8721c6cb0fe4, Piece::Truth(p_d27b8721c6cb0fe4)),
        (0xd59449bac9b5e6e5, Piece::Body(p_d59449bac9b5e6e5)),
        (0xeb4c95ebe72239b9, Piece::Body(p_eb4c95ebe72239b9)),
        (0xfb7099078794fb05, Piece::Body(p_fb7099078794fb05)),
    ],
};
