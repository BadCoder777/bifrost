pub struct Frame {
    pub msg_type: u16,
    pub sequence_id: u32,
    pub payload: Vec<u8>,
}

pub enum ProtocolError {
    InvalidMagicByte,
    BadChecksum,
    BufferTooSmall,
}

pub fn serializeData(data: &Frame) -> Vec<u8> {
    todo!()
}

pub fn deserializeData(frame: &[u8]) -> Result<Frame, ProtocolError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
