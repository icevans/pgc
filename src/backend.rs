use core::panic;
use std::io::{BufRead, Cursor, Read};

#[repr(u16)]
#[derive(Debug)]
enum FieldFormatCode {
    Text = 0,
    Binary = 1,
}

// TODO: This should be TryFrom since it's fallible
impl From<u16> for FieldFormatCode {
    fn from(value: u16) -> Self {
        match value {
            0 => Self::Text,
            1 => Self::Binary,
            _ => panic!("invalid field format code"),
        }
    }
}

#[derive(Debug)]
pub struct FieldDescription {
    pub name: String,
    table_id: u32,
    col_attr_id: u16,
    data_type_id: u32,
    data_type_size: u16,
    data_type_modifier: u32,
    format_code: FieldFormatCode,
}

#[derive(Debug)]
pub enum Message {
    AuthenticationOk,
    BackendKeyData {
        process_id: u32,
        secret_key: Vec<u8>,
    },
    ParameterStatus {
        name: String,
        value: String,
    },
    ReadyForQuery,
    RowDescription {
        fields: Vec<FieldDescription>,
    },
    DataRow {
        column_values: Vec<Vec<u8>>,
    },
    Close,
    EmptyQueryResponse,
    CommandComplete,
    ErrorResponse,
    NoticeResponse,
}

// TODO: This should become TryFrom, since it is fallible
impl From<&[u8]> for Message {
    fn from(raw_message: &[u8]) -> Self {
        let family = raw_message[0] as char;
        let message_length = u32::from_be_bytes(raw_message[1..5].try_into().unwrap());

        match family {
            'R' => {
                assert!(
                    message_length == 8,
                    "incorrect length for authentication message"
                );
                let auth_type = u32::from_be_bytes(raw_message[5..9].try_into().unwrap());
                match auth_type {
                    0 => Self::AuthenticationOk,
                    _ => panic!("unknown auth message"),
                }
            }
            'K' => {
                assert!(
                    message_length > 8,
                    "incorrect length BackendKeyData message"
                );
                let process_id = u32::from_be_bytes(raw_message[5..9].try_into().unwrap());
                let secret_key = raw_message[9..].to_vec();

                Self::BackendKeyData {
                    process_id,
                    secret_key,
                }
            }
            'S' => {
                let content = &raw_message[5..];
                let divider = content
                    .iter()
                    .position(|b| *b == 0)
                    .expect("strings must be null terminated");

                let name_bytes = &content[0..divider];
                let value_bytes = &content[divider + 1..content.len() - 1];
                let name =
                    std::str::from_utf8(name_bytes).expect("invalid string for parameter name");
                let value =
                    std::str::from_utf8(value_bytes).expect("invalid string for parameter value");
                Self::ParameterStatus {
                    name: name.to_owned(),
                    value: value[0..].to_owned(),
                }
            }
            'T' => {
                let content = &raw_message[5..];
                let mut cursor = Cursor::new(content);

                let mut num_fields_bytes: [u8; 2] = [0; 2];
                cursor.read_exact(&mut num_fields_bytes).unwrap();
                let num_fields = u16::from_be_bytes(num_fields_bytes);

                let mut fields: Vec<FieldDescription> = Vec::new();

                for _ in 0..num_fields {
                    let mut field_name_bytes: Vec<u8> = Vec::new();
                    cursor.read_until(0, &mut field_name_bytes).unwrap();
                    field_name_bytes.pop();
                    let name = std::str::from_utf8(&field_name_bytes).unwrap();

                    let mut table_id_bytes: [u8; 4] = [0; 4];
                    cursor.read_exact(&mut table_id_bytes).unwrap();
                    let table_id = u32::from_be_bytes(table_id_bytes);

                    let mut col_attr_num_bytes: [u8; 2] = [0; 2];
                    cursor.read_exact(&mut col_attr_num_bytes).unwrap();
                    let col_attr_id = u16::from_be_bytes(col_attr_num_bytes);

                    let mut data_type_id_bytes: [u8; 4] = [0; 4];
                    cursor.read_exact(&mut data_type_id_bytes).unwrap();
                    let data_type_id = u32::from_be_bytes(data_type_id_bytes);

                    let mut data_type_size_bytes: [u8; 2] = [0; 2];
                    cursor.read_exact(&mut data_type_size_bytes).unwrap();
                    let data_type_size = u16::from_be_bytes(data_type_size_bytes);

                    let mut data_type_modifier_bytes: [u8; 4] = [0; 4];
                    cursor.read_exact(&mut data_type_modifier_bytes).unwrap();
                    let data_type_modifier = u32::from_be_bytes(data_type_modifier_bytes);

                    let mut format_code_bytes: [u8; 2] = [0; 2];
                    cursor.read_exact(&mut format_code_bytes).unwrap();
                    let format_code: FieldFormatCode = u16::from_be_bytes(format_code_bytes).into();

                    let field_description = FieldDescription {
                        name: name.to_owned(),
                        table_id,
                        col_attr_id,
                        data_type_id,
                        data_type_size,
                        data_type_modifier,
                        format_code,
                    };

                    fields.push(field_description);
                }

                Self::RowDescription { fields }
            }
            'D' => {
                let content = &raw_message[5..];
                let mut cursor = Cursor::new(content);

                let mut num_column_bytes: [u8; 2] = [0; 2];
                cursor.read_exact(&mut num_column_bytes).unwrap();
                let num_columns = u16::from_be_bytes(num_column_bytes);

                let mut column_values: Vec<Vec<u8>> = Vec::with_capacity(num_columns as usize);

                let cursor_ref = &mut cursor;

                for _ in 0..num_columns {
                    let mut value_length_bytes: [u8; 4] = [0; 4];
                    cursor_ref.read_exact(&mut value_length_bytes).unwrap();
                    let stupid_value_length = i32::from_be_bytes(value_length_bytes);

                    if stupid_value_length == -1 {
                        column_values.push(vec![0]);
                        continue;
                    }

                    let value_length: u64 = stupid_value_length.try_into().unwrap();

                    let mut value_bytes = Vec::new();
                    cursor_ref
                        .take(value_length)
                        .read_to_end(&mut value_bytes)
                        .unwrap();

                    column_values.push(value_bytes);
                }

                Self::DataRow { column_values }
            }
            'E' => Self::ErrorResponse, // TODO: there's information here, parse it
            'C' => Self::CommandComplete, // TODO: This actually contains information
            'Z' => Self::ReadyForQuery,
            _ => todo!(),
        }
    }
}
