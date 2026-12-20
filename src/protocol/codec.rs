use std::fmt;

pub const MAX_PACKET_SIZE: usize = 65_507;
pub const MAX_ARGUMENTS: usize = 256;

#[derive(Debug, Clone, PartialEq)]
pub enum OscArgument {
    Int(i32),
    Float(f32),
    String(String),
    Blob(Vec<u8>),
}

impl OscArgument {
    pub fn as_int(&self) -> Option<i32> {
        match self {
            Self::Int(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_float(&self) -> Option<f32> {
        match self {
            Self::Float(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }
}

impl From<i32> for OscArgument {
    fn from(value: i32) -> Self {
        Self::Int(value)
    }
}

impl From<bool> for OscArgument {
    fn from(value: bool) -> Self {
        Self::Int(i32::from(value))
    }
}

impl From<f32> for OscArgument {
    fn from(value: f32) -> Self {
        Self::Float(value)
    }
}

impl From<String> for OscArgument {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for OscArgument {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<Vec<u8>> for OscArgument {
    fn from(value: Vec<u8>) -> Self {
        Self::Blob(value)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct OscMessage {
    pub address: String,
    pub arguments: Vec<OscArgument>,
}

impl OscMessage {
    pub fn new(address: impl Into<String>, arguments: Vec<OscArgument>) -> Self {
        Self {
            address: address.into(),
            arguments,
        }
    }

    pub fn query(address: impl Into<String>) -> Self {
        Self::new(address, Vec::new())
    }

    pub fn encode(&self) -> Result<Vec<u8>, OscCodecError> {
        encode(self)
    }

    pub fn decode(packet: &[u8]) -> Result<Self, OscCodecError> {
        decode(packet)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OscCodecError {
    EmptyPacket,
    PacketTooLarge,
    InvalidAddress,
    InvalidUtf8,
    MissingTerminator,
    InvalidTypeTags,
    UnsupportedTypeTag(char),
    TooManyArguments,
    Truncated,
    BlobTooLarge,
}

impl fmt::Display for OscCodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyPacket => write!(f, "empty OSC packet"),
            Self::PacketTooLarge => write!(f, "OSC packet exceeds UDP size limit"),
            Self::InvalidAddress => write!(f, "invalid OSC address"),
            Self::InvalidUtf8 => write!(f, "OSC string is not UTF-8"),
            Self::MissingTerminator => write!(f, "unterminated OSC string"),
            Self::InvalidTypeTags => write!(f, "invalid OSC type tags"),
            Self::UnsupportedTypeTag(tag) => write!(f, "unsupported OSC type tag '{tag}'"),
            Self::TooManyArguments => write!(f, "too many OSC arguments"),
            Self::Truncated => write!(f, "truncated OSC packet"),
            Self::BlobTooLarge => write!(f, "OSC blob is too large"),
        }
    }
}

impl std::error::Error for OscCodecError {}

pub fn encode_string(value: &str) -> Result<Vec<u8>, OscCodecError> {
    if value.as_bytes().contains(&0) {
        return Err(OscCodecError::InvalidUtf8);
    }
    let mut bytes = Vec::with_capacity((value.len() + 4) & !3);
    bytes.extend_from_slice(value.as_bytes());
    bytes.push(0);
    while !bytes.len().is_multiple_of(4) {
        bytes.push(0);
    }
    Ok(bytes)
}

fn decode_string<'a>(packet: &'a [u8], cursor: &mut usize) -> Result<&'a str, OscCodecError> {
    let bytes = packet.get(*cursor..).ok_or(OscCodecError::Truncated)?;
    let length = bytes
        .iter()
        .position(|byte| *byte == 0)
        .ok_or(OscCodecError::MissingTerminator)?;
    let value = std::str::from_utf8(&bytes[..length]).map_err(|_| OscCodecError::InvalidUtf8)?;
    let padded = length
        .checked_add(4)
        .map(|length| length & !3)
        .ok_or(OscCodecError::Truncated)?;
    *cursor = cursor.checked_add(padded).ok_or(OscCodecError::Truncated)?;
    if *cursor > packet.len() {
        return Err(OscCodecError::Truncated);
    }
    Ok(value)
}

fn read_i32(packet: &[u8], cursor: &mut usize) -> Result<i32, OscCodecError> {
    let end = cursor.checked_add(4).ok_or(OscCodecError::Truncated)?;
    let bytes: [u8; 4] = packet
        .get(*cursor..end)
        .ok_or(OscCodecError::Truncated)?
        .try_into()
        .map_err(|_| OscCodecError::Truncated)?;
    *cursor = end;
    Ok(i32::from_be_bytes(bytes))
}

pub fn encode(message: &OscMessage) -> Result<Vec<u8>, OscCodecError> {
    if !message.address.starts_with('/') || message.address.as_bytes().contains(&0) {
        return Err(OscCodecError::InvalidAddress);
    }
    if message.arguments.len() > MAX_ARGUMENTS {
        return Err(OscCodecError::TooManyArguments);
    }
    let mut tags = String::with_capacity(message.arguments.len() + 1);
    tags.push(',');
    for argument in &message.arguments {
        tags.push(match argument {
            OscArgument::Int(_) => 'i',
            OscArgument::Float(_) => 'f',
            OscArgument::String(_) => 's',
            OscArgument::Blob(_) => 'b',
        });
    }
    let mut packet = encode_string(&message.address)?;
    packet.extend_from_slice(&encode_string(&tags)?);
    for argument in &message.arguments {
        match argument {
            OscArgument::Int(value) => packet.extend_from_slice(&value.to_be_bytes()),
            OscArgument::Float(value) => packet.extend_from_slice(&value.to_bits().to_be_bytes()),
            OscArgument::String(value) => packet.extend_from_slice(&encode_string(value)?),
            OscArgument::Blob(value) => {
                let length = i32::try_from(value.len()).map_err(|_| OscCodecError::BlobTooLarge)?;
                packet.extend_from_slice(&length.to_be_bytes());
                packet.extend_from_slice(value);
                while !packet.len().is_multiple_of(4) {
                    packet.push(0);
                }
            }
        }
    }
    if packet.len() > MAX_PACKET_SIZE {
        return Err(OscCodecError::PacketTooLarge);
    }
    Ok(packet)
}

pub fn decode(packet: &[u8]) -> Result<OscMessage, OscCodecError> {
    if packet.is_empty() {
        return Err(OscCodecError::EmptyPacket);
    }
    if packet.len() > MAX_PACKET_SIZE {
        return Err(OscCodecError::PacketTooLarge);
    }
    let mut cursor = 0;
    let address = decode_string(packet, &mut cursor)?;
    if !address.starts_with('/') {
        return Err(OscCodecError::InvalidAddress);
    }
    if cursor == packet.len() {
        return Ok(OscMessage::query(address));
    }
    let tags = decode_string(packet, &mut cursor)?;
    if !tags.starts_with(',') {
        return Err(OscCodecError::InvalidTypeTags);
    }
    if tags.len() - 1 > MAX_ARGUMENTS {
        return Err(OscCodecError::TooManyArguments);
    }
    let mut arguments = Vec::with_capacity(tags.len() - 1);
    for tag in tags[1..].chars() {
        arguments.push(match tag {
            'i' => OscArgument::Int(read_i32(packet, &mut cursor)?),
            'f' => OscArgument::Float(f32::from_bits(read_i32(packet, &mut cursor)? as u32)),
            's' | 'S' => OscArgument::String(decode_string(packet, &mut cursor)?.to_owned()),
            'b' => {
                let length = read_i32(packet, &mut cursor)?;
                let length = usize::try_from(length).map_err(|_| OscCodecError::BlobTooLarge)?;
                let end = cursor.checked_add(length).ok_or(OscCodecError::Truncated)?;
                let value = packet
                    .get(cursor..end)
                    .ok_or(OscCodecError::Truncated)?
                    .to_vec();
                cursor = end
                    .checked_add(3)
                    .map(|end| end & !3)
                    .ok_or(OscCodecError::Truncated)?;
                if cursor > packet.len() {
                    return Err(OscCodecError::Truncated);
                }
                OscArgument::Blob(value)
            }
            other => return Err(OscCodecError::UnsupportedTypeTag(other)),
        });
    }
    if cursor > packet.len() || packet[cursor..].iter().any(|byte| *byte != 0) {
        return Err(OscCodecError::Truncated);
    }
    Ok(OscMessage::new(address, arguments))
}

pub fn meter_floats(message: &OscMessage) -> Result<Vec<f32>, OscCodecError> {
    let Some(OscArgument::Blob(blob)) = message.arguments.first() else {
        return Err(OscCodecError::InvalidTypeTags);
    };
    if blob.len() < 4 {
        return Err(OscCodecError::Truncated);
    }
    let count =
        u32::from_le_bytes(blob[..4].try_into().map_err(|_| OscCodecError::Truncated)?) as usize;
    let required = count
        .checked_mul(4)
        .and_then(|n| n.checked_add(4))
        .ok_or(OscCodecError::Truncated)?;
    if required > blob.len() {
        return Err(OscCodecError::Truncated);
    }
    Ok(blob[4..required]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|bytes| f32::from_le_bytes(*bytes))
        .collect())
}

pub fn subscription_ints(message: &OscMessage) -> Result<Vec<i32>, OscCodecError> {
    let Some(OscArgument::Blob(blob)) = message.arguments.first() else {
        return Err(OscCodecError::InvalidTypeTags);
    };
    if blob.len() < 4 || blob.len() % 4 != 0 {
        return Err(OscCodecError::Truncated);
    }
    let byte_count =
        u32::from_le_bytes(blob[..4].try_into().map_err(|_| OscCodecError::Truncated)?) as usize;
    if byte_count != blob.len() {
        return Err(OscCodecError::Truncated);
    }
    Ok(blob[4..]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|bytes| i32::from_le_bytes(*bytes))
        .collect())
}

pub fn subscription_strings(message: &OscMessage) -> Result<Vec<String>, OscCodecError> {
    let Some(OscArgument::Blob(blob)) = message.arguments.first() else {
        return Err(OscCodecError::InvalidTypeTags);
    };
    if blob.len() < 4 {
        return Err(OscCodecError::Truncated);
    }
    blob[4..]
        .as_chunks::<32>()
        .0
        .iter()
        .map(|bytes| {
            let length = bytes
                .iter()
                .position(|byte| *byte == 0)
                .unwrap_or(bytes.len());
            std::str::from_utf8(&bytes[..length])
                .map(str::to_owned)
                .map_err(|_| OscCodecError::InvalidUtf8)
        })
        .collect()
}

pub fn packed_i16_levels(message: &OscMessage) -> Result<Vec<f32>, OscCodecError> {
    let Some(OscArgument::Blob(blob)) = message.arguments.first() else {
        return Err(OscCodecError::InvalidTypeTags);
    };
    Ok(blob
        .as_chunks::<2>()
        .0
        .iter()
        .map(|bytes| i16::from_le_bytes(*bytes) as f32 / 256.0)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_all_argument_types() {
        let message = OscMessage::new(
            "/test",
            vec![
                1.into(),
                0.5.into(),
                "hello".into(),
                vec![1, 2, 3, 4, 5].into(),
            ],
        );
        assert_eq!(decode(&encode(&message).unwrap()).unwrap(), message);
    }

    #[test]
    fn decodes_empty_and_legacy_queries() {
        assert_eq!(decode(b"/info\0\0\0").unwrap(), OscMessage::query("/info"));
        assert_eq!(
            decode(b"/info\0\0\0,\0\0\0").unwrap(),
            OscMessage::query("/info")
        );
    }

    #[test]
    fn rejects_truncated_and_trailing_packets() {
        assert_eq!(decode(b"/a\0\0,i\0\0\0"), Err(OscCodecError::Truncated));
        let mut packet = encode(&OscMessage::new("/a", vec![1.into()])).unwrap();
        packet.push(1);
        assert_eq!(decode(&packet), Err(OscCodecError::Truncated));
    }

    #[test]
    fn decodes_little_endian_meter_payload() {
        let mut blob = 2_u32.to_le_bytes().to_vec();
        blob.extend_from_slice(&0.25_f32.to_le_bytes());
        blob.extend_from_slice(&0.75_f32.to_le_bytes());
        let message = OscMessage::new("/meters/0", vec![blob.into()]);
        assert_eq!(meter_floats(&message).unwrap(), vec![0.25, 0.75]);
    }
}
