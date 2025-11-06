pub fn notchian_digest(hash: &[u8]) -> Box<str> {
    let mut hash = hash.to_vec();

    let negative = hash[0] & 0b1000_0000 != 0;

    let mut digest = String::with_capacity(hash.len() + usize::from(negative));

    if negative {
        digest.push('-');
        two_complement(&mut hash);
    }

    digest.extend(
        hash
            .into_iter()
            // split into hex digits
            .flat_map(|x| [x >> 4, x & 0xF])
            // skip leading zeros
            .skip_while(|&x| x == 0)
            // convert to hex characters
            .map(|x| char::from_digit(u32::from(x), 16).expect("x is valid hex")),
    );

    digest.into_boxed_str()
}

fn two_complement(bytes: &mut [u8]) {
    let mut carry = true;
    for byte in bytes.iter_mut().rev() {
        (*byte, carry) = (!*byte).overflowing_add(u8::from(carry));
    }
}

#[cfg(test)]
mod tests {
    use sha1::{
        Digest as _,
        Sha1,
    };

    use super::*;

    fn calc_hash(name: &[u8]) -> Box<str> {
        let mut hasher = Sha1::new();
        hasher.update(name);
        let hash = hasher.finalize();
        notchian_digest(&hash)
    }

    #[test]
    fn calc_hashes() {
        assert_eq!(
            b"4ed1f46bbe04bc756bcb17c0c7ce3e4632f06a48",
            calc_hash(b"Notch").as_bytes()
        );
        assert_eq!(
            b"-7c9d5b0044c130109a5d7b5fb5c317c02b4e28c1",
            calc_hash(b"jeb_").as_bytes()
        );
        assert_eq!(
            b"88e16a1019277b15d58faf0541e11910eb756f6",
            calc_hash(b"simon").as_bytes()
        );
    }
}
