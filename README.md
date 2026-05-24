# Mirrors and Lasers

A solution to the optical safe mechanism problem: determine whether a laser
beam can be guided through a grid of mirrors to reach a detector, and if not,
find every empty cell where dropping a single mirror would make it possible.

## Building and Running

```bash
cargo build --release
cargo run --release < input/case1.txt
```

Or pipe directly:

```bash
echo "5 6 1 4
2 3
1 2
2 5
4 2
5 5" | cargo run --release
```

## Running Tests

```bash
cargo test                                # fast tests
cargo test --release -- --ignored         # stress test (200 000 mirrors)
```

## Code Layout

```
src/
├── main.rs     thin CLI: read stdin, parse, solve, write stdout
├── lib.rs      module declarations + public re-exports
├── types.rs    Direction, MirrorType, reflect()
├── grid.rs     sparse mirror grid + next_mirror lookup
├── beam.rs     Segment enum + trace_beam
├── parse.rs    Input::parse and ParseError
└── solver.rs   solve() + sweep-line intersection
tests/
└── integration.rs  black-box tests against the public API
```

## Design Decisions

### Algorithm: Two-Pass Beam Tracing with Segment Intersection

1. **Forward trace** — simulate the beam from the laser entry point (row 1,
   entering from the left). Record every straight-line segment.
2. **Backward trace** — simulate a beam from the detector (last row, entering
   from the right). This traces the path any beam *must* follow to reach the
   detector.
3. **Intersection** — a valid mirror placement exists at every empty cell where
   a forward segment crosses a backward segment perpendicularly. The mirror at
   that cell redirects the forward beam onto the backward path.

### Key Insight: All Perpendicular Intersections Are Valid

For any perpendicular crossing of a forward segment and a backward segment,
exactly one of `/` or `\` reflects the forward direction into the reverse of
the backward direction. So the only filter needed is "the cell is empty" — no
per-cell mirror compatibility check is required.

### Sweep-Line Intersection

A naïve double loop over forward × backward segment pairs is `O(S_f · S_b)`,
which is up to ~10¹² operations at the spec's worst case (`m, n ≤ 2·10⁵`).
Instead, intersections are found with a sweep:

- Each backward-vertical segment emits two events: `Activate(col)` at its
  starting row and `Deactivate(col)` at its ending row + 1.
- Each forward-horizontal segment emits one `Query(col_lo, col_hi)` event at
  its row.
- Events are sorted by `(row, tiebreak)` where the tiebreak is
  `Activate < Query < Deactivate` so verticals beginning or ending exactly on a
  query row remain visible to that query.
- The sweep maintains a `BTreeSet<col>` of currently active vertical columns;
  each query reads `live.range(col_lo..=col_hi)` to enumerate crossings.

The same machinery runs symmetrically for forward verticals × backward
horizontals.

### Sparse Grid Representation

The grid is up to 10⁶ × 10⁶ but holds at most 4·10⁵ mirrors. Mirrors are
stored in `HashMap<row, BTreeSet<col>>` and `HashMap<col, BTreeSet<row>>`, and
`next_mirror` uses `BTreeSet::range` for `O(log m)` lookup along the beam's
direction.

### Coordinate Type

All coordinates fit comfortably in `i32` (`r, c ≤ 10⁶`). Using `i32` instead
of `i64` halves the size of `BTreeSet` and `HashMap` keys, which matters on
the hot `next_mirror` path.

### Loop Detection

A pathological mirror configuration can trap the beam in a cycle. The trace
records `(mirror_position, incoming_direction)` and terminates the moment a
state repeats.

### Parsing

`Input::parse` returns a typed `Result<Input, ParseError>`. `ParseError`
carries line numbers and a description for missing/short/out-of-bounds lines,
so a malformed input fails with a clear message rather than panicking.

### Complexity

- **Time** — `O((m + n) log(m + n))` for tracing and intersection. Worst-case
  intersection is bounded by the sweep's `O((S_f + S_b) log S + K)` where K is
  the number of intersections actually found.
- **Space** — `O(m + n)` for the mirror index, segment lists, and event Vecs.

## AI Disclosure

This solution was developed with assistance from Claude for code generation and refactoring.
