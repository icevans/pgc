# PGC

A simple synchronous PostgreSQL client from scratch. Very much a work in
progress and the public interface will be changing rapidly. This is mainly
an exercise in learning about the [PostgreSQL message protocol](https://www.postgresql.org/docs/current/protocol-overview.html).

## Tests

```
$ docker compose up -d  
$ cargo test
```

## Running the main binary

There is a binary crate in this library for now that serves as a demo for using
the client library. To run it:

```
$ docker compose up -d
$ cargo test
```
