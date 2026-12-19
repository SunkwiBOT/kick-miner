pub fn random_hex(bytes: usize) -> String {
    let mut buffer = vec![0u8; bytes];

    rand::fill(&mut buffer[..]);
    hex::encode(buffer)
}

pub fn random_device_id() -> String {
    random_hex(16)
}

// ! RFC 4122 version 4: the version/variant nibbles are fixed, the rest random.
pub fn random_uuid_v4() -> String {
    let mut bytes = [0u8; 16];

    rand::fill(&mut bytes);
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;

    let hex = hex::encode(bytes);

    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

pub fn random_uuid_v7() -> String {
    uuid::Uuid::now_v7().to_string()
}
