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
