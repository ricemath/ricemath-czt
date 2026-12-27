//! The public transform docs state their precision and buffer contracts.

#[test]
fn public_functions_state_precision_errors_and_examples() {
    let sources = [
        include_str!("../src/complex.rs"),
        include_str!("../src/direct.rs"),
        include_str!("../src/fast.rs"),
        include_str!("../src/spiral.rs"),
        include_str!("../src/zoom.rs"),
        include_str!("../src/band.rs"),
        include_str!("../src/uncertainty.rs"),
    ];
    let mut count = 0;
    for source in sources {
        let mut docs = String::new();
        for line in source.lines() {
            let line = line.trim();
            if let Some(text) = line.strip_prefix("///") {
                docs.push_str(text);
                docs.push('\n');
            } else if line.starts_with("pub fn ") || line.starts_with("pub const fn ") {
                count += 1;
                assert!(docs.contains("# Examples"), "{line}: no example");
                assert!(docs.contains("# Errors"), "{line}: no error rule");
                assert!(docs.contains("f32"), "{line}: no precision rule");
                docs.clear();
            } else if !line.starts_with("#[") {
                docs.clear();
            }
        }
    }
    assert_eq!(count, 16);
}
