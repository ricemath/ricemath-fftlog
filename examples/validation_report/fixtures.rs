//! Checked fixture input for the validation report.

use core::fmt::Display;
use core::str::FromStr;

/// One fixture row used by the report.
pub(super) struct Row {
    pub(super) args: Vec<&'static str>,
    pub(super) value: &'static str,
    pub(super) scale: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_rows_are_errors() {
        assert!(parse_rows("report", "report\tmissing").is_err());
        assert!(parse_rows("report", "report\t\t\t\t").is_err());
        assert!(parse_rows("report", "report\tx\tbad\tvalue\t1").is_err());
        assert!(parse_rows("report", "report\tx\t\tvalue\t1;2").is_err());
        assert!(parse_rows("report", "other\tx\t\tvalue\t1").is_err());
    }

    #[test]
    fn values_and_error_rows_keep_their_fields() -> Result<(), String> {
        let rows = parse_rows("report", "report\tx;y\t\tvalue\t1\nreport\tz\tbad\t\t1")?;
        assert_eq!(rows.len(), 2);
        let first = rows.first().ok_or("missing value row")?;
        assert_eq!(first.args, ["x", "y"]);
        assert_eq!((first.value, first.scale), ("value", "1"));
        assert_eq!(rows.get(1).ok_or("missing error row")?.value, "");
        Ok(())
    }

    #[test]
    fn lists_reject_bad_numbers_and_skip_empty_items() {
        assert_eq!(list::<i32>("1,,2,"), Ok(vec![1, 2]));
        assert!(list::<f64>("1,bad").is_err());
        assert_eq!(list::<f64>(""), Ok(vec![]));
    }
}

/// Parse rows of one function without unchecked field access.
fn parse_rows(function: &str, text: &'static str) -> Result<Vec<Row>, String> {
    let mut found = Vec::new();
    for line in text.lines() {
        let mut fields = line.split('\t');
        if fields.next() != Some(function) {
            continue;
        }
        let (Some(args), Some(error), Some(value), Some(scale)) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return Err(format!("too few fixture fields for {function}"));
        };
        if args.is_empty() || (!error.is_empty() && !value.is_empty()) || scale.contains(';') {
            return Err(format!("invalid fixture row for {function}"));
        }
        found.push(Row {
            args: args.split(';').collect(),
            value,
            scale,
        });
    }
    if found.is_empty() {
        return Err(format!("no fixture rows for {function}"));
    }
    Ok(found)
}

/// Read the existing reference rows for a function.
pub(super) fn rows(function: &str) -> Result<Vec<Row>, String> {
    let text = include_str!("../../tests/fixtures/values.tsv");
    // The first two lines are the fixture header.
    let data = text.splitn(3, '\n').nth(2).ok_or("no fixture data")?;
    parse_rows(function, data)
}

/// Parse a comma-separated list and report the first invalid number.
pub(super) fn list<T: FromStr<Err: Display>>(text: &str) -> Result<Vec<T>, String> {
    text.split(',')
        .filter(|item| !item.is_empty())
        .map(|item| {
            item.parse()
                .map_err(|error| format!("bad fixture number {item}: {error}"))
        })
        .collect()
}
