use protocol::types::Uuid;

pub fn calc_offline_uuid<T: AsRef<[u8]>>(name: T) -> Uuid {
    let input = [b"OfflinePlayer:", name.as_ref()].concat();

    let mut bytes: [u8; 16] = md5::compute(input).0;

    bytes[6] = (bytes[6] & 0x0F) | 0x30; // version 3
    bytes[8] = (bytes[8] & 0x3F) | 0x80; // variant RFC 4122

    Uuid(u128::from_be_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_offline_uuid() {
        assert_eq!(
            "b50ad385-829d-3141-a216-7e7d7539ba7f",
            calc_offline_uuid(b"Notch").to_string()
        );
        assert_eq!(
            "a762f560-4fce-3236-812a-b80efff0b62b",
            calc_offline_uuid(b"jeb_").to_string()
        );
        assert_eq!(
            "cb9d2864-e6f3-3f0e-bd00-04b6b9b3248f",
            calc_offline_uuid(b"simon").to_string()
        );
    }
}
