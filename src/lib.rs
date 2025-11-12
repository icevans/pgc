use std::{
    fmt::Debug,
    io::{self, BufReader, Read, Write},
    net::TcpStream,
};
use thiserror::Error;

mod backend;
mod frontend;
mod stream;

#[derive(Debug, Error)]
pub enum ConnectError {
    #[error("an error occurred connecting to postgres")]
    Generic,
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("unexpected message from postgres during startup")]
    UnexpectedStartupMessage,
}

#[derive(Debug, Error)]
pub enum QueryError {
    #[error("an error occurred during query execution")]
    Generic,
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("unexpected message from postgres during query response")]
    UnexpectedQueryResponseMessage,
}

#[derive(Debug)]
pub struct PgClient<T: Read + Write> {
    host: String,
    port: u16,
    database: String,
    username: String,
    stream: Option<T>,
}

impl<T: Read + Write> PgClient<T> {
    pub fn new(host: &str, port: u16, database: &str, username: &str) -> Self {
        Self {
            host: host.to_owned(),
            port,
            database: database.to_owned(),
            username: username.to_owned(),
            stream: None,
        }
    }
}

impl PgClient<TcpStream> {
    fn open_socket(&mut self) -> io::Result<()> {
        if self.stream.is_some() {
            return Ok(());
        }

        let connection_string = format!("{}:{}", self.host, self.port);
        let stream = TcpStream::connect(connection_string)?;

        self.stream = Some(stream);
        Ok(())
    }

    pub fn connect(mut self) -> Result<Self, ConnectError> {
        self.open_socket()?;
        self.authenticate()?;

        Ok(self)
    }
}

impl<T: Read + Write> PgClient<T> {
    fn authenticate(&mut self) -> Result<(), ConnectError> {
        let Some(stream) = self.stream.as_mut() else {
            panic!("authenticate called before establishing stream");
        };

        let startup_message = frontend::StartupMessage::new(3, 2, &self.username, &self.database);
        let startup_message_bytes: Vec<u8> = startup_message.into();

        stream.write_all(&startup_message_bytes)?;

        let mut reader = BufReader::new(stream);

        // TODO: Break on error too!
        loop {
            let raw_message = stream::read_message(&mut reader);
            let message: backend::Message = raw_message.as_slice().into();
            println!("Received: {:?}", message);

            match message {
                backend::Message::AuthenticationOk => continue,
                backend::Message::ParameterStatus { name: _, value: _ } => continue,
                backend::Message::BackendKeyData {
                    process_id: _,
                    secret_key: _,
                } => continue,
                backend::Message::ReadyForQuery => break,
                backend::Message::ErrorResponse => return Err(ConnectError::Generic),
                _ => return Err(ConnectError::UnexpectedStartupMessage),
            }
        }

        Ok(())
    }

    pub fn simple_query(
        &mut self,
        query: &str,
    ) -> Result<(Vec<String>, Vec<Vec<String>>), QueryError> {
        let Some(stream) = self.stream.as_mut() else {
            panic!("called before establishing stream");
        };

        let query = frontend::Query::new(query);
        println!("Running query: {}", query);
        let query_bytes: Vec<u8> = query.into();
        stream.write_all(&query_bytes)?;

        let mut reader = BufReader::new(stream);

        let mut columns = vec![];
        let mut rows: Vec<Vec<String>> = vec![];

        loop {
            let raw_message = stream::read_message(&mut reader);
            let message: backend::Message = raw_message.as_slice().into();
            println!("Received: {:?}", message);

            match message {
                backend::Message::RowDescription { fields } => {
                    for field in fields {
                        columns.push(field.name);
                    }
                }
                backend::Message::DataRow { column_values } => {
                    // TODO: assuming text format for now
                    rows.push(
                        column_values
                            .into_iter()
                            .map(|c| String::from_utf8(c).unwrap())
                            .collect(),
                    );
                }
                backend::Message::ReadyForQuery => break,
                backend::Message::ErrorResponse => return Err(QueryError::Generic),
                _ => continue,
            }
        }

        Ok((columns, rows))
    }
}
