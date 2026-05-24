use std::collections::{BTreeSet, HashSet};

use crate::beam::{trace_beam, Segment};
use crate::grid::Grid;
use crate::parse::Input;
use crate::types::{Coord, Direction, MirrorType};

pub fn solve(input: &Input) -> String {
    let mut grid = Grid::new(input.rows, input.cols);
    for &(r, c) in &input.forward_mirrors {
        grid.insert(r, c, MirrorType::Forward);
    }
    for &(r, c) in &input.backward_mirrors {
        grid.insert(r, c, MirrorType::Backward);
    }

    let fwd = trace_beam(&grid, 1, 0, Direction::Right);
    if fwd.reached_detector {
        return "0".to_string();
    }

    let bwd = trace_beam(&grid, input.rows, input.cols + 1, Direction::Left);

    let fwd_h = horizontals(&fwd.segments);
    let fwd_v = verticals(&fwd.segments);
    let bwd_h = horizontals(&bwd.segments);
    let bwd_v = verticals(&bwd.segments);

    // For every perpendicular crossing of a forward segment and a backward
    // segment, exactly one of '/' or '\' reflects the forward beam into the
    // reverse direction of the backward beam — so the only filter needed is
    // "the cell isn't already occupied".
    let mut candidates: HashSet<(Coord, Coord)> = HashSet::new();
    let mut emit = |row: Coord, col: Coord| {
        if !grid.has_mirror(row, col) {
            candidates.insert((row, col));
        }
    };

    intersect(&fwd_h, &bwd_v, &mut emit);
    intersect(&bwd_h, &fwd_v, &mut emit);

    if candidates.is_empty() {
        return "impossible".to_string();
    }

    let smallest = candidates
        .iter()
        .min()
        .copied()
        .expect("candidates is non-empty");
    format!("{} {} {}", candidates.len(), smallest.0, smallest.1)
}

#[derive(Clone, Copy)]
struct HSeg {
    row: Coord,
    col_lo: Coord,
    col_hi: Coord,
}

#[derive(Clone, Copy)]
struct VSeg {
    col: Coord,
    row_lo: Coord,
    row_hi: Coord,
}

fn horizontals(segs: &[Segment]) -> Vec<HSeg> {
    segs.iter()
        .filter_map(|s| match *s {
            Segment::Horizontal {
                row, col_lo, col_hi, ..
            } if col_lo <= col_hi => Some(HSeg { row, col_lo, col_hi }),
            _ => None,
        })
        .collect()
}

fn verticals(segs: &[Segment]) -> Vec<VSeg> {
    segs.iter()
        .filter_map(|s| match *s {
            Segment::Vertical {
                col, row_lo, row_hi, ..
            } if row_lo <= row_hi => Some(VSeg { col, row_lo, row_hi }),
            _ => None,
        })
        .collect()
}

/// Sweep-line intersection of horizontal and vertical segments.
///
/// Builds an event stream sorted by row, maintains a BTreeSet of "currently
/// active" columns from the verticals, and at each horizontal's row queries
/// the live set for columns inside the horizontal's column range.
///
/// Cost: O((H + V) log(H + V) + K) where K is the number of intersections.
fn intersect(
    horizontals: &[HSeg],
    verticals: &[VSeg],
    emit: &mut impl FnMut(Coord, Coord),
) {
    enum Event {
        Activate(Coord),
        Deactivate(Coord),
        Query { col_lo: Coord, col_hi: Coord, h_idx: usize },
    }

    // Tiebreak at same row: Activate (0) < Query (1) < Deactivate (2).
    // This makes a vertical that starts/ends exactly on a query row visible
    // to that query.
    let mut events: Vec<(Coord, u8, Event)> =
        Vec::with_capacity(2 * verticals.len() + horizontals.len());

    for v in verticals {
        events.push((v.row_lo, 0, Event::Activate(v.col)));
        events.push((v.row_hi + 1, 2, Event::Deactivate(v.col)));
    }
    for (i, h) in horizontals.iter().enumerate() {
        events.push((
            h.row,
            1,
            Event::Query {
                col_lo: h.col_lo,
                col_hi: h.col_hi,
                h_idx: i,
            },
        ));
    }
    events.sort_unstable_by_key(|&(row, order, _)| (row, order));

    let mut live: BTreeSet<Coord> = BTreeSet::new();
    for (_, _, ev) in events {
        match ev {
            Event::Activate(c) => {
                live.insert(c);
            }
            Event::Deactivate(c) => {
                live.remove(&c);
            }
            Event::Query { col_lo, col_hi, h_idx } => {
                let row = horizontals[h_idx].row;
                for &c in live.range(col_lo..=col_hi) {
                    emit(row, c);
                }
            }
        }
    }
}
