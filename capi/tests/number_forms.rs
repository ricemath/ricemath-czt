//! Shared-index coverage of C number forms.

#[test]
fn number_forms_shared_index_has_c_exports() {
    let index = include_str!("../../docs/number-forms.tsv");
    let header = include_str!("../include/ricemath_czt.h");
    for row in index.lines().skip(1) {
        let columns: Vec<_> = row.split('\t').collect();
        let name = columns[1];
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if columns[column] != "-" {
                assert!(
                    header.contains(&format!(" rm_czt_{name}_{suffix}(")),
                    "{name}_{suffix}"
                );
            }
        }
    }
}
