use std::io::Read;

// TODO: This should be fallible
pub fn read_message(reader: &mut impl Read) -> Vec<u8> {
    let mut message: Vec<u8> = vec![];
    reader
        .take(5)
        .read_to_end(&mut message)
        .expect("didn't read enough header bytes");

    let message_length = u32::from_be_bytes(message[1..5].try_into().unwrap());
    reader
        .take(message_length as u64 - 4)
        .read_to_end(&mut message)
        .expect("didn't read enough content bytes");

    message
}
