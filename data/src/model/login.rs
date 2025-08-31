pub mod clientbound {
    use codec::dec::Decode;
    use codec::enc::Encode;
    use json::JsonValue;

    #[derive(Debug, Decode, Encode)]
    pub struct LoginDisconnect {
        pub reason: JsonValue,
    }

    #[derive(Debug, Decode, Encode)]
    pub struct Hello {
        pub server_id: String,
        pub public_key: Vec<u8>,
        pub verify_token: Vec<u8>,
        pub should_authenticate: bool,
    }

    #[derive(Debug, Decode, Encode)]
    pub struct LoginCompression {
        #[codec(varint)]
        pub size: i32,
    }
}

pub mod serverbound {
    use codec::Uuid;
    use codec::dec::Decode;
    use codec::enc::Encode;

    #[derive(Debug, Decode, Encode)]
    pub struct Hello {
        pub name: String,
        pub uuid: Uuid,
    }
}
