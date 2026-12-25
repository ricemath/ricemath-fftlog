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
        "ifht",
        "no reference rows; checked by the round trip with fht",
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
fn documented() -> Vec<&'static str> {
    include_str!("../docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(str::trim)
        .collect()
}

/// The names in the validation report.
fn reported() -> Vec<&'static str> {
    include_str!("../docs/validation-report.json")
        .lines()
        .filter_map(|l| l.split("\"name\":\"").nth(1))
        .filter_map(|r| r.split('"').next())
        .collect()
}

#[test]
fn every_documented_function_is_reported_or_excused() {
    let (report, docs) = (reported(), documented());
    assert!(!docs.is_empty() && !report.is_empty());
    for name in docs {
        let excused = NOT_IN_REPORT.iter().find(|(n, _)| *n == name);
        match (report.contains(&name), excused) {
            (false, None) => panic!("{name} is neither in the report nor in NOT_IN_REPORT"),
            (false, Some((_, reason))) => assert!(!reason.trim().is_empty(), "{name}: no reason"),
            (true, Some(_)) => panic!("{name} is in the report and in NOT_IN_REPORT"),
            (true, None) => {}
        }
    }
}

#[test]
fn not_in_report_names_are_documented() {
    let docs = documented();
    for (name, _) in NOT_IN_REPORT {
        assert!(docs.contains(name), "{name} has no section");
    }
}
