pub fn generate_verify_token() -> [u8; 4] {
    let mut token = [0_u8; 4];
    fastrand::fill(&mut token);
    token
}
