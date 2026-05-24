use std::fmt;
use std::num::ParseIntError;

use crate::types::Coord;

#[derive(Debug)]
pub enum ParseError {
    MissingHeader,
    HeaderFieldCount { found: usize },
    MissingMirrorLine { kind: &'static str, index: usize },
    MirrorFieldCount { line: usize, found: usize },
    InvalidInteger { line: usize, source: ParseIntError },
    OutOfBounds { line: usize, row: Coord, col: Coord },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::MissingHeader => write!(f, "input is empty: missing header line"),
            ParseError::HeaderFieldCount { found } => {
                write!(f, "header must have 4 integers, found {found}")
            }
            ParseError::MissingMirrorLine { kind, index } => {
                write!(f, "missing {kind} mirror line at index {index}")
            }
            ParseError::MirrorFieldCount { line, found } => {
                write!(f, "line {line}: mirror line must have 2 integers, found {found}")
            }
            ParseError::InvalidInteger { line, source } => {
                write!(f, "line {line}: invalid integer ({source})")
            }
            ParseError::OutOfBounds { line, row, col } => {
                write!(f, "line {line}: mirror at ({row}, {col}) is out of grid bounds")
            }
        }
    }
}

impl std::error::Error for ParseError {}

pub struct Input {
    pub rows: Coord,
    pub cols: Coord,
    pub forward_mirrors: Vec<(Coord, Coord)>,
    pub backward_mirrors: Vec<(Coord, Coord)>,
}

impl Input {
    pub fn parse(text: &str) -> Result<Self, ParseError> {
        let mut lines = text.lines().enumerate().map(|(i, l)| (i + 1, l));

        let (header_line_no, header) = lines.next().ok_or(ParseError::MissingHeader)?;
        let header_nums = parse_ints(header_line_no, header)?;
        if header_nums.len() != 4 {
            return Err(ParseError::HeaderFieldCount {
                found: header_nums.len(),
            });
        }
        let rows = header_nums[0];
        let cols = header_nums[1];
        let m = header_nums[2] as usize;
        let n = header_nums[3] as usize;

        let forward_mirrors = read_mirrors(&mut lines, m, "forward", rows, cols)?;
        let backward_mirrors = read_mirrors(&mut lines, n, "backward", rows, cols)?;

        Ok(Input {
            rows,
            cols,
            forward_mirrors,
            backward_mirrors,
        })
    }
}

fn read_mirrors<'a, I>(
    lines: &mut I,
    count: usize,
    kind: &'static str,
    rows: Coord,
    cols: Coord,
) -> Result<Vec<(Coord, Coord)>, ParseError>
where
    I: Iterator<Item = (usize, &'a str)>,
{
    let mut out = Vec::with_capacity(count);
    for index in 0..count {
        let (line_no, line) = lines
            .next()
            .ok_or(ParseError::MissingMirrorLine { kind, index })?;
        let nums = parse_ints(line_no, line)?;
        if nums.len() != 2 {
            return Err(ParseError::MirrorFieldCount {
                line: line_no,
                found: nums.len(),
            });
        }
        let (r, c) = (nums[0], nums[1]);
        if r < 1 || r > rows || c < 1 || c > cols {
            return Err(ParseError::OutOfBounds {
                line: line_no,
                row: r,
                col: c,
            });
        }
        out.push((r, c));
    }
    Ok(out)
}

fn parse_ints(line_no: usize, line: &str) -> Result<Vec<Coord>, ParseError> {
    line.split_whitespace()
        .map(|s| {
            s.parse::<Coord>()
                .map_err(|source| ParseError::InvalidInteger { line: line_no, source })
        })
        .collect()
}
