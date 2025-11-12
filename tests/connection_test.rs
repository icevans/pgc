use assert_matches::assert_matches;
use pgc::{ConnectError, PgClient};

#[test]
fn test_connect_success() {
    let pgc = PgClient::new("localhost", 5432, "test", "user").connect();

    assert!(pgc.is_ok(), "Expected connection to succeed");
}

#[test]
fn test_connect_failure_tcp() {
    let pgc = PgClient::new("fake-host", 5432, "test", "user").connect();

    assert_matches!(pgc, Err(ConnectError::Io(_)))
}

#[test]
fn test_connect_failure_postgres() {
    let pgc = PgClient::new("localhost", 5432, "not-a-database", "user").connect();

    assert_matches!(pgc, Err(ConnectError::Generic))
}
