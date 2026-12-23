//! The fixture results program: the count, the line format, the exceptions and the repeat.

#[cfg(test)]
#[path = "../examples/fixture_results.rs"]
mod program;

#[cfg(test)]
fn fixture_row_count() -> usize {
    include_str!("../../tests/fixtures/values.tsv")
        .lines()
        .skip(2)
        .filter(|l| !l.is_empty())
        .count()
}

#[cfg(test)]
fn report() -> program::Report {
    // The program entry point is part of the module, and the test keeps it in use.
    let entry: fn() -> std::process::ExitCode = program::main;
    core::hint::black_box(entry);
    program::render().unwrap()
}

#[test]
fn the_lines_and_the_listed_exceptions_cover_every_fixture_row() {
    let r = report();
    let lines = r.text.lines().filter(|l| l.starts_with("R\t")).count();
    assert_eq!(lines, r.lines);
    assert_eq!(lines + program::EXCEPTIONS.len(), fixture_row_count());
    assert!(
        r.failures.is_empty(),
        "outside the tolerance: {:?}",
        r.failures
    );
}

#[test]
fn the_exception_list_is_exact() {
    // No fixture row lacks a public function, so no name is listed.
    assert_eq!(program::EXCEPTIONS, []);
}

#[test]
fn end_line_has_the_same_count() {
    let r = report();
    let last = r.text.lines().last().unwrap();
    assert_eq!(last, format!("END {}", r.lines));
    assert!(r.text.ends_with('\n'));
}

#[test]
fn every_line_has_eight_fields() {
    let r = report();
    for line in r.text.lines().filter(|l| l.starts_with("R\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 8, "{line}");
        assert!(["f64", "f32", "text"].contains(&f[1]), "{line}");
        assert!(f[2].parse::<usize>().is_ok(), "{line}");
        assert!(f[3].contains(':'), "{line}");
        assert!(f[4].split(',').all(|t| !t.is_empty()), "{line}");
        assert!(f[5].split(',').all(|t| !t.is_empty()), "{line}");
        assert_eq!(f[6], "0", "{line}");
        assert_eq!(f[7], "-", "{line}");
    }
}

#[test]
fn two_runs_give_equal_text() {
    assert_eq!(report().text, report().text);
}
