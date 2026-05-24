# Code Review — Mirrors and Lasers

Review of the current implementation in `src/main.rs`, ordered by importance.

## Strengths

- Sparse grid representation (`HashMap<row, BTreeSet<col>>`) is well-suited to the 10⁶×10⁶ grid with only 4×10⁵ mirrors.
- The bidirectional trace + intersection insight is clean and correct.
- Loop detection on `(mirror, incoming_dir)` is right.
- The README documents reasoning, complexity, and AI use as required.

## Issues

### 1. Performance: intersection step is worst-case O(S²) — main.rs:301-346

For r=c=10⁶ and m=n=2×10⁵ (the spec's max), the forward and backward traces can each produce ~4×10⁵ segments. The double `for` loop is then ~1.6×10¹¹ operations. The README claims "S is much smaller in practice", but a long zig-zag path defeats that.

#### Why the current code is O(S²)

```rust
for fh in &fwd_horiz {       // every forward horizontal segment
    for bv in &bwd_vert {    // × every backward vertical segment
        // does (fh, bv) cross?
    }
}
```

The vast majority of pairs don't cross — we're paying for "find pairs that intersect" by enumerating all pairs.

#### Reframing geometrically

Each forward-horizontal segment is a horizontal line at row `r_f` covering columns `[a_f, b_f]`.
Each backward-vertical segment is a vertical line at column `c_b` covering rows `[a_b, b_b]`.

They cross at exactly one cell `(r_f, c_b)`, when:
- `c_b ∈ [a_f, b_f]`
- `r_f ∈ [a_b, b_b]`

This is the classic **horizontal-vs-vertical segment intersection** problem.

#### Fix: sweep line + ordered set

Sweep top-to-bottom. Maintain a "live set" of columns — backward-vertical segments whose row range currently contains the sweep row.

Three event kinds, all keyed by row:
1. *Activate* at row `a_b`: `live.insert(c_b)`
2. *Deactivate* at row `b_b + 1`: `live.remove(c_b)`
3. *Query* at row `r_f`: `live.range(a_f..=b_f)` yields all crossing columns

```
live = BTreeSet<i32>
events = sorted by row
for event in row order:
    match event:
        Activate(c):      live.insert(c)
        Deactivate(c):    live.remove(c)
        Query(a, b, r_f): for c in live.range(a..=b): record (r_f, c)
```

**Total cost:** `O((S_f + S_b) · log S + K)` where K is the number of actual intersections, versus `O(S_f · S_b)` today.

Mirror the same machinery for `fwd_vert × bwd_horiz` (sweep by column).

### 2. Counting correctness — verify "count once" invariant

Spec: *"a position where both / and \ open the safe counts just once."*

Within one (forward-segment, backward-segment) pair, `needed_mirror` selects exactly one mirror type, so no double-counting. Across different pairs at the same cell, the `HashSet<(i64, i64)>` collapses duplicates. Correct, but the guarantee depends on `needed_mirror` returning `Some` for *all* perpendicular crossings — worth a test that locks this in.

### 3. Redundant `needed_mirror` check — main.rs:316, 340

For every perpendicular forward/backward crossing, exactly one of `/` or `\` works (the README notes this). The `if needed_mirror(...).is_some()` branch is always true here — dead code. Either drop it, or return the chosen mirror type and `assert!` non-None to encode the invariant.

### 4. `i64` is overkill

`r, c ≤ 10⁶` and `m, n ≤ 2×10⁵` — all values fit in `i32` (or `u32`). Switching halves the size of `BTreeSet` nodes and `HashMap` keys, which matters for cache behavior on the hot `next_mirror` path.

### 5. Input parsing reads everything into a `String` first — main.rs:359-372

`stdin().lock().lines().collect().join("\n")` allocates the whole input. Using `BufReader` and reading line-by-line is faster and uses bounded memory. Not catastrophic at 5MB max input, but it's a smell.

### 6. `unwrap()` everywhere on parse — main.rs:259-278

Acceptable for a competitive-programming-style assignment, but a single bad input panics with no context. A `parse_input -> Result<Input, ParseError>` would make the code feel more production-quality at low cost.

### 7. Single-file layout

400 lines in `main.rs` mix types, grid logic, beam tracing, intersection, I/O, and tests. Splitting into `grid.rs`, `beam.rs`, `solver.rs`, `main.rs` would make the structure self-documenting and let `solve()` take typed inputs instead of a raw `&str`.

### 8. Test coverage is thin — main.rs:374-416

Five tests, mostly the spec examples. Worth adding:
- Loop case (mirror configuration that traps the beam).
- A `k` value that's non-trivial (not just 2).
- A position where both `/` and `\` work — to exercise the "count once" rule.
- A large-input smoke test (gated `#[ignore]` or release-only).
- Beam already at the detector for a 1×n grid with no mirrors.

### 9. Minor polish

- `Segment` would be cleaner as an enum `Horizontal { row, cols } | Vertical { col, rows }` than a flat struct + `is_horizontal()` helper.
- `dir_id: u8` at main.rs:139 duplicates the `Direction` enum; `#[repr(u8)]` on `Direction` removes it.
- The two intersection loops at main.rs:301-346 are near-duplicates; one helper parameterized by axis would dedupe.
- Beam-exit detection at main.rs:188 only treats `Direction::Right` exits at the bottom row as "reached" — correct, but a comment tying that to the spec would help future readers.

## Recommended priority

To tighten before submission: **(1) O(S²) intersection step**, **(4) i32**, **(8) better tests**. The rest is polish.
