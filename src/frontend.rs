const MESSAGE_LENGTH_LENGTH: u32 = 4;

pub struct StartupMessage {
    proto_major_version: u16,
    proto_minor_version: u16,
    user: String,
    database: String,
}

impl StartupMessage {
    pub fn new(
        proto_major_version: u16,
        proto_minor_version: u16,
        user: &str,
        database: &str,
    ) -> Self {
        StartupMessage {
            proto_major_version,
            proto_minor_version,
            user: user.to_owned(),
            database: database.to_owned(),
        }
    }
}

impl From<StartupMessage> for Vec<u8> {
    fn from(message: StartupMessage) -> Self {
        let major_proto_bytes = message.proto_major_version.to_be_bytes();
        let minor_proto_bytes = message.proto_minor_version.to_be_bytes();
        let user_bytes = format!("user\0{}\0", message.user).into_bytes();
        let database_bytes = format!("database\0{}\0", message.database).into_bytes();

        let length = MESSAGE_LENGTH_LENGTH
            + major_proto_bytes.len() as u32
            + minor_proto_bytes.len() as u32
            + user_bytes.len() as u32
            + database_bytes.len() as u32
            + 1; // for  null message terminator byte

        let length_bytes = length.to_be_bytes();

        let mut message_as_bytes = Vec::new();
        message_as_bytes.extend_from_slice(&length_bytes);
        message_as_bytes.extend_from_slice(&major_proto_bytes);
        message_as_bytes.extend_from_slice(&minor_proto_bytes);
        message_as_bytes.extend_from_slice(&user_bytes);
        message_as_bytes.extend_from_slice(&database_bytes);
        message_as_bytes.push(0); // null message terminator

        message_as_bytes
    }
}

#[derive(Debug)]
pub struct Query {
    query_string: String,
}

impl std::fmt::Display for Query {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.query_string)
    }
}

impl Query {
    pub fn new(query_string: &str) -> Self {
        Query {
            query_string: query_string.to_owned(),
        }
    }
}

impl From<Query> for Vec<u8> {
    fn from(query: Query) -> Self {
        let message_type: u8 = 'Q' as u8;
        let query_string_bytes = query.query_string.into_bytes();
        let length = MESSAGE_LENGTH_LENGTH + query_string_bytes.len() as u32 + 1;
        let length_bytes = length.to_be_bytes();

        let mut query_as_bytes = Vec::new();
        query_as_bytes.push(message_type);
        query_as_bytes.extend_from_slice(&length_bytes);
        query_as_bytes.extend_from_slice(&query_string_bytes);
        query_as_bytes.push(0);

        query_as_bytes
    }
}
