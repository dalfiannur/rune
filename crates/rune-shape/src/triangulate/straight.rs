//! Vertices a ring passes straight through. Rounding leaves such a vertex a hair off the line
//! between its neighbours, where ear clipping reads the hair as area and emits a sliver: its
//! antialiased edges have no side to face, and shade the half-plane across its whole bounds.

/// Whether `b` lies within `reach` of the segment from `a` to `c`. A spike, which turns back on
/// itself, does not pass straight through.
fn through(a: [f64; 2], b: [f64; 2], c: [f64; 2], reach: f64) -> bool {
    let (ux, uy) = (c[0] - a[0], c[1] - a[1]);
    let off = ux * (b[1] - a[1]) - uy * (b[0] - a[0]);
    off * off <= reach * reach * (ux * ux + uy * uy)
        && (b[0] - a[0]) * (c[0] - b[0]) + (b[1] - a[1]) * (c[1] - b[1]) > 0.0
}

/// The indices of the corners of the ring of `n` vertices `at` gives, in order, when it passes
/// straight through any of them; `None`, without allocating, when every vertex is a corner.
pub(super) fn corners(n: usize, at: impl Fn(usize) -> [f64; 2]) -> Option<Vec<usize>> {
    // How far rounding an `f32` coordinate as far out as the farthest one can move a vertex.
    let farthest = (0..n).map(&at).fold(1.0_f64, |m, [x, y]| m.max(x.abs()).max(y.abs()));
    let reach = 4.0 * f64::from(f32::EPSILON) * farthest;
    if !(0..n).any(|i| through(at((i + n - 1) % n), at(i), at((i + 1) % n), reach)) {
        return None;
    }
    let mut kept: Vec<usize> = Vec::with_capacity(n);
    for i in 0..n {
        while let [.., a, b] = kept[..]
            && through(at(a), at(b), at(i), reach)
        {
            kept.pop();
        }
        kept.push(i);
    }
    // The ring closes: its ends may be straight through too.
    while kept.len() >= 3 {
        let m = kept.len();
        if through(at(kept[m - 2]), at(kept[m - 1]), at(kept[0]), reach) {
            kept.pop();
        } else if through(at(kept[m - 1]), at(kept[0]), at(kept[1]), reach) {
            kept.remove(0);
        } else {
            break;
        }
    }
    Some(kept)
}
