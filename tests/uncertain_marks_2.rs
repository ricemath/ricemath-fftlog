//! The four functions of this task have a reason or a form, and no mark `to do` in the column `reason`.
#![cfg(test)]

use std::fs;
use std::path::PathBuf;

#[test]
fn no_function_of_this_task_says_to_do_for_uncertain() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join("docs/number-forms");
    if !dir.is_dir() {
        eprintln!("docs/number-forms is absent: the unpacked package, nothing to check");
        return;
    }
    let wanted = [
        ("coefficient", "coefficients"),
        ("gamma", "ln_gamma"),
        ("grid", "log_grid"),
        ("mellin", "inverse_mellin"),
    ];
    for (module, name) in wanted {
        let text = fs::read_to_string(dir.join(format!("{module}.tsv"))).expect("list is readable");
        let line = text
            .lines()
            .find(|l| l.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: line is absent"));
        let reason = line.split('\t').nth(8).unwrap_or("");
        let uncertain = reason
            .split(';')
            .any(|p| p.trim().starts_with("uncertain: to do"));
        assert!(
            !uncertain,
            "{module}::{name}: the reason has `uncertain: to do`"
        );
    }
}
