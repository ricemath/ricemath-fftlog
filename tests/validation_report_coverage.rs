//! Each documented function is in the validation report or in `NOT_IN_REPORT` with a reason.

/// Functions with a page section and no fixture rows, each with the reason.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "log_grid",
        "no reference rows; checked by the exact ratio of neighbours",
    ),
    (
        "reciprocal_center",
        "no reference rows; checked by the exact product rule",
    ),
    (
        "spherical_bessel",
        "no reference rows; checked by closed-form Gaussian pairs",
    ),
    (
        "ispherical_bessel",
        "no reference rows; checked by the round trip",
    ),
    (
        "mellin",
        "no reference rows; checked by the closed-form pair 1/(1+x^2)",
    ),
    (
        "inverse_mellin",
        "no reference rows; checked by the round trip",
    ),
    (
        "hankel_ogata",
        "no reference rows; checked by closed-form Gaussian pairs",
    ),
    ("fht_scratch_len", "helper that returns a length; no values"),
    (
        "mellin_scratch_len",
        "helper that returns a length; no values",
    ),
    (
        "fht_u_scratch_len",
        "helper that returns a length; no values",
    ),
    (
        "fht_u",
        "no reference rows; checked by properties against fht",
    ),
    (
        "ifht_u",
        "no reference rows; checked by properties against ifht",
    ),
    (
        "spherical_bessel_u",
        "no reference rows; checked by properties",
    ),
    (
        "ispherical_bessel_u",
        "no reference rows; checked by properties",
    ),
    ("mellin_u", "no reference rows; checked by properties"),
    (
        "amplitude_phase_std",
        "no reference rows; checked by properties",
    ),
];

/// The names of the sections `### name` of the functions page.
#[cfg(test)]
fn documented() -> Vec<&'static str> {
    include_str!("../docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(str::trim)
        .collect()
}

/// The names in the validation report.
#[cfg(test)]
fn reported() -> Vec<&'static str> {
    include_str!("../docs/validation-report.json")
        .lines()
        .filter_map(|l| l.split("\"name\":\"").nth(1))
        .filter_map(|r| r.split('"').next())
        .collect()
}

/// Check that every documented function is either in `report` or in `not_in_report` with a reason,
/// and never in both.
#[cfg(test)]
fn check_coverage(
    docs: &[&str],
    report: &[&str],
    not_in_report: &[(&str, &str)],
) -> Result<(), String> {
    for &name in docs {
        let excused = not_in_report.iter().find(|(n, _)| *n == name);
        match (report.contains(&name), excused) {
            (false, None) => {
                return Err(format!(
                    "{name} is neither in the report nor in NOT_IN_REPORT"
                ));
            }
            (false, Some((_, reason))) => {
                if reason.trim().is_empty() {
                    return Err(format!("{name}: no reason"));
                }
            }
            (true, Some(_)) => {
                return Err(format!("{name} is in the report and in NOT_IN_REPORT"));
            }
            (true, None) => {}
        }
    }
    Ok(())
}

#[test]
fn every_documented_function_is_reported_or_excused() {
    let (report, docs) = (reported(), documented());
    assert!(!docs.is_empty() && !report.is_empty());
    assert_eq!(
        check_coverage(&docs, &report, NOT_IN_REPORT),
        Ok(()),
        "coverage check failed"
    );
}

#[test]
fn not_in_report_names_are_documented() {
    let docs = documented();
    for (name, _) in NOT_IN_REPORT {
        assert!(docs.contains(name), "{name} has no section");
    }
}

#[test]
fn coverage_check_rejects_missing_blank_or_duplicate_entries() {
    assert!(check_coverage(&["fht", "ifht"], &["fht"], &[]).is_err());
    assert!(check_coverage(&["fht", "ifht"], &["fht"], &[("ifht", "   ")]).is_err());
    assert!(check_coverage(&["fht"], &["fht"], &[("fht", "duplicate")]).is_err());
}
