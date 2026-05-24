use mirrors_and_lasers::{solve, Input};

fn run(text: &str) -> String {
    let input = Input::parse(text).expect("input should parse");
    solve(&input)
}

#[test]
fn spec_case_1() {
    let input = "5 6 1 4\n2 3\n1 2\n2 5\n4 2\n5 5";
    assert_eq!(run(input), "2 4 3");
}

#[test]
fn spec_case_2_already_open() {
    let input = "100 100 0 2\n1 77\n100 77";
    assert_eq!(run(input), "0");
}

#[test]
fn spec_case_3_impossible_no_mirrors() {
    let input = "100 100 0 0";
    assert_eq!(run(input), "impossible");
}

#[test]
fn single_row_already_open() {
    // 1×N grid, no mirrors: the beam enters row 1 going right and exits row 1
    // (which is also the last row) going right — detector hit immediately.
    assert_eq!(run("1 1 0 0"), "0");
    assert_eq!(run("1 5 0 0"), "0");
    assert_eq!(run("1 1000000 0 0"), "0");
}

#[test]
fn impossible_no_mirrors_two_rows() {
    // 2×2 with no mirrors needs at least two mirrors to bend the beam from the
    // top row's right exit to the bottom row's right exit, so a single drop
    // can't fix it.
    assert_eq!(run("2 2 0 0"), "impossible");
}

#[test]
fn loop_terminates() {
    // Four mirrors form a closed cycle that traps the forward beam:
    //   row 1, col 3 = '\'    row 1, col 1 = '/'
    //   row 3, col 3 = '/'    row 3, col 1 = '\'
    // The beam enters row 1 going right, bounces around the cycle, and would
    // loop forever without detection. Backward trace exits row 5 to the left.
    // The test's job is to confirm solve() terminates and returns a valid
    // answer (here: "impossible", since no candidate cell intersects both
    // partial traces).
    let input = "5 5 2 2\n1 1\n3 3\n1 3\n3 1";
    assert_eq!(run(input), "impossible");
}

#[test]
fn parse_error_missing_header() {
    assert!(Input::parse("").is_err());
}

#[test]
fn parse_error_short_mirror_line() {
    assert!(Input::parse("5 5 1 0\n2").is_err());
}

#[test]
fn parse_error_out_of_bounds() {
    assert!(Input::parse("5 5 1 0\n9 1").is_err());
}

#[test]
#[ignore = "stress test; run with `cargo test --release -- --ignored`"]
fn stress_dense_diagonal() {
    // 200 000 forward mirrors arranged on a diagonal inside a 10^6 × 10^6
    // grid. With the sweep-line intersection this completes in well under a
    // second; the old O(S^2) loop would be measured in minutes.
    let n: i32 = 200_000;
    let mut s = format!("1000000 1000000 {n} 0\n");
    for i in 1..=n {
        s.push_str(&format!("{i} {i}\n"));
    }
    let _ = run(&s);
}
