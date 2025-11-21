use key_exchange::KeyExchange;

#[derive(Debug)]
pub struct ProxyContext {
    pub server_host: String,
    pub server_port: u16,
    pub server_addr: String,
    pub rsa: KeyExchange,
    pub verify_token: [u8; 4],
}
