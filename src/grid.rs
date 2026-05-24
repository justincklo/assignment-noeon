use std::collections::{BTreeSet, HashMap};

use crate::types::{Coord, Direction, MirrorType};

pub struct Grid {
    pub rows: Coord,
    pub cols: Coord,
    by_row: HashMap<Coord, BTreeSet<Coord>>,
    by_col: HashMap<Coord, BTreeSet<Coord>>,
    mirrors: HashMap<(Coord, Coord), MirrorType>,
}

impl Grid {
    pub fn new(rows: Coord, cols: Coord) -> Self {
        Grid {
            rows,
            cols,
            by_row: HashMap::new(),
            by_col: HashMap::new(),
            mirrors: HashMap::new(),
        }
    }

    pub fn insert(&mut self, row: Coord, col: Coord, mirror: MirrorType) {
        self.by_row.entry(row).or_default().insert(col);
        self.by_col.entry(col).or_default().insert(row);
        self.mirrors.insert((row, col), mirror);
    }

    pub fn mirror_at(&self, row: Coord, col: Coord) -> Option<MirrorType> {
        self.mirrors.get(&(row, col)).copied()
    }

    pub fn has_mirror(&self, row: Coord, col: Coord) -> bool {
        self.mirrors.contains_key(&(row, col))
    }

    /// Find the next mirror when traveling in `dir` from (row, col).
    /// Returns None if the beam exits the grid first.
    pub fn next_mirror(&self, row: Coord, col: Coord, dir: Direction) -> Option<(Coord, Coord)> {
        match dir {
            Direction::Right => self
                .by_row
                .get(&row)
                .and_then(|cols| cols.range((col + 1)..).next().copied())
                .filter(|&c| c <= self.cols)
                .map(|c| (row, c)),
            Direction::Left => self
                .by_row
                .get(&row)
                .and_then(|cols| cols.range(..col).next_back().copied())
                .filter(|&c| c >= 1)
                .map(|c| (row, c)),
            Direction::Down => self
                .by_col
                .get(&col)
                .and_then(|rows| rows.range((row + 1)..).next().copied())
                .filter(|&r| r <= self.rows)
                .map(|r| (r, col)),
            Direction::Up => self
                .by_col
                .get(&col)
                .and_then(|rows| rows.range(..row).next_back().copied())
                .filter(|&r| r >= 1)
                .map(|r| (r, col)),
        }
    }
}
