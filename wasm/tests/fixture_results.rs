//! The program `examples/fixture_results.rs` prints one line for every fixture row.

#[path = "../examples/fixture_results.rs"]
mod program;

/// Keeps `main` in use: the test runs the code of the example, not its entry point.
const _: fn() -> std::process::ExitCode = program::main;

/// The number of data rows in the fixture file.
fn fixture_rows() -> usize {
    let text = include_str!("../../tests/fixtures/values.tsv");
    text.lines().skip(2).filter(|l| !l.is_empty()).count()
}

#[test]
fn the_lines_and_the_exceptions_cover_every_fixture_row() {
    let (text, count) = program::render().unwrap_or_default();
    assert_eq!(count + program::EXCEPTIONS.len(), fixture_rows());
    assert!(program::EXCEPTIONS.is_empty(), "{:?}", program::EXCEPTIONS);
    assert!(count > 0);
    let last = text.lines().last().unwrap_or_default();
    assert_eq!(last, format!("END\t{count}"));
    assert_eq!(text.lines().filter(|l| l.starts_with("R\t")).count(), count);
}

#[test]
fn two_runs_give_equal_text() {
    assert_eq!(program::render(), program::render());
    assert!(program::render().is_ok());
}

#[test]
fn each_line_has_eight_fields_and_a_known_shape() {
    let (text, count) = program::render().unwrap_or_default();
    let lines: Vec<&str> = text.lines().take(count).collect();
    assert_eq!(lines.len(), count);
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 8, "{line}");
        assert_eq!(f.first(), Some(&"R"));
        assert_eq!(f.get(1), Some(&"f64"));
        assert!(f.get(2).is_some_and(|n| n.parse::<usize>().is_ok()));
        assert!(f.get(3).is_some_and(|n| n.contains(':')));
        assert!(f.iter().all(|x| !x.is_empty()));
        assert_eq!((f.get(6), f.get(7)), (Some(&"0"), Some(&"-")));
    }
}
