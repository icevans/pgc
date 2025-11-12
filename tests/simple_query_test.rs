use assert_matches::assert_matches;
use pgc::{PgClient, QueryError};

#[test]
fn test_fixed_simple_query() {
    let mut pgc = PgClient::new("localhost", 5432, "test", "user")
        .connect()
        .expect("failed to connect");

    let (column_names, rows) = pgc
        .simple_query("SELECT 1 + 1 AS sum;")
        .expect("query failed unexpectedly");

    let expected_column_names = vec!["sum"];
    let expected_rows = vec![vec!["2"]];

    assert_eq!(column_names, expected_column_names);
    assert_eq!(rows, expected_rows);
}

#[test]
fn test_fixed_simple_query_multiple_rows() {
    let mut pgc = PgClient::new("localhost", 5432, "test", "user")
        .connect()
        .expect("failed to connect");

    let (column_names, rows) = pgc
        .simple_query("SELECT 1 + 1 AS sum, 0 AS num;")
        .expect("query failed unexpectedly");

    let expected_column_names = vec!["sum", "num"];
    let expected_rows = vec![vec!["2", "0"]];

    assert_eq!(column_names, expected_column_names);
    assert_eq!(rows, expected_rows);
}

#[test]
fn test_simple_query_error() {
    let mut pgc = PgClient::new("localhost", 5432, "test", "user")
        .connect()
        .expect("failed to connect");

    let result = pgc.simple_query("SELECT WHERE GROUP BY;");

    assert_matches!(result, Err(QueryError::Generic));
}
