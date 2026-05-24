use std::collections::HashSet;

use crate::grid::Grid;
use crate::types::{reflect, Coord, Direction};

/// A straight-line piece of the beam's path.
#[derive(Debug)]
pub enum Segment {
    Horizontal {
        row: Coord,
        col_lo: Coord,
        col_hi: Coord,
        dir: Direction,
    },
    Vertical {
        col: Coord,
        row_lo: Coord,
        row_hi: Coord,
        dir: Direction,
    },
}

pub struct TraceResult {
    pub segments: Vec<Segment>,
    pub reached_detector: bool,
}

/// Trace a beam from a position just outside the grid.
///
/// `start_row`/`start_col` is the cell from which the *first step* is taken in
/// `start_dir`. The detector is at the right edge of the last row, so the
/// trace returns `reached_detector = true` only when the beam exits the grid
/// going Right out of the last row.
pub fn trace_beam(
    grid: &Grid,
    start_row: Coord,
    start_col: Coord,
    start_dir: Direction,
) -> TraceResult {
    let mut segments = Vec::new();
    let mut row = start_row;
    let mut col = start_col;
    let mut dir = start_dir;

    // (mirror_row, mirror_col, incoming_direction) — second visit means a loop.
    let mut visited: HashSet<(Coord, Coord, u8)> = HashSet::new();

    loop {
        match grid.next_mirror(row, col, dir) {
            Some((mr, mc)) => {
                segments.push(segment_to_mirror(row, col, mr, mc, dir));

                if !visited.insert((mr, mc, dir as u8)) {
                    return TraceResult {
                        segments,
                        reached_detector: false,
                    };
                }

                let mirror = grid
                    .mirror_at(mr, mc)
                    .expect("next_mirror returned a non-mirror cell");
                dir = reflect(dir, mirror);
                row = mr;
                col = mc;
            }
            None => {
                let (seg, reached) = segment_to_exit(row, col, dir, grid);
                segments.push(seg);
                return TraceResult {
                    segments,
                    reached_detector: reached,
                };
            }
        }
    }
}

fn segment_to_mirror(row: Coord, col: Coord, mr: Coord, mc: Coord, dir: Direction) -> Segment {
    match dir {
        Direction::Right => Segment::Horizontal {
            row,
            col_lo: col + 1,
            col_hi: mc - 1,
            dir,
        },
        Direction::Left => Segment::Horizontal {
            row,
            col_lo: mc + 1,
            col_hi: col - 1,
            dir,
        },
        Direction::Down => Segment::Vertical {
            col,
            row_lo: row + 1,
            row_hi: mr - 1,
            dir,
        },
        Direction::Up => Segment::Vertical {
            col,
            row_lo: mr + 1,
            row_hi: row - 1,
            dir,
        },
    }
}

fn segment_to_exit(row: Coord, col: Coord, dir: Direction, grid: &Grid) -> (Segment, bool) {
    match dir {
        // Detector is reached only when exiting the last row to the right.
        Direction::Right => (
            Segment::Horizontal {
                row,
                col_lo: col + 1,
                col_hi: grid.cols,
                dir,
            },
            row == grid.rows,
        ),
        Direction::Left => (
            Segment::Horizontal {
                row,
                col_lo: 1,
                col_hi: col - 1,
                dir,
            },
            false,
        ),
        Direction::Down => (
            Segment::Vertical {
                col,
                row_lo: row + 1,
                row_hi: grid.rows,
                dir,
            },
            false,
        ),
        Direction::Up => (
            Segment::Vertical {
                col,
                row_lo: 1,
                row_hi: row - 1,
                dir,
            },
            false,
        ),
    }
}
