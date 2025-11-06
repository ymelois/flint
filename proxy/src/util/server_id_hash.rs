use sha1::{
    Digest as _,
    Sha1,
};

pub fn calc_server_id_hash<P>(
    shared_secret: &[u8; 16],
    public_key_der: P,
) -> Box<str>
where
    P: AsRef<[u8]>,
{
    let mut hasher = Sha1::new();
    hasher.update(b""); // empty server id
    hasher.update(shared_secret);
    hasher.update(public_key_der);
    let hash = hasher.finalize();

    super::digest::notchian_digest(&hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calc_hashes() {
        let shared_secret = [0_u8; 16];

        assert_eq!(
            b"-12db1ed7df0d06ff51c7c4833b0d4ce3bfd24e42",
            calc_server_id_hash(&shared_secret, [0]).as_bytes()
        );
        assert_eq!(
            b"1b69d765862555d95cdd99e762a688954ad65ec3",
            calc_server_id_hash(&shared_secret, [1]).as_bytes()
        );
        assert_eq!(
            b"3a5b5bff0dea1f06f4902ba6471407316b506886",
            calc_server_id_hash(&shared_secret, [2]).as_bytes()
        );
    }
}
