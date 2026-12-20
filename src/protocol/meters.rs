use super::codec::{OscArgument, OscCodecError, OscMessage, meter_floats, packed_i16_levels};

pub const METER_COUNT: usize = 17;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeterSpec {
    pub id: u8,
    pub arguments: &'static [i32],
    pub encoding: MeterEncoding,
    pub value_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeterEncoding {
    Floats,
    PackedI16,
}

const NO_ARGS: &[i32] = &[];
const CHANNEL_ARG: &[i32] = &[0];
const CHANNEL_GROUP_ARGS: &[i32] = &[0, 0];

pub static METERS: &[MeterSpec] = &[
    MeterSpec {
        id: 0,
        arguments: NO_ARGS,
        encoding: MeterEncoding::Floats,
        value_count: 48,
    },
    MeterSpec {
        id: 1,
        arguments: NO_ARGS,
        encoding: MeterEncoding::Floats,
        value_count: 96,
    },
    MeterSpec {
        id: 2,
        arguments: NO_ARGS,
        encoding: MeterEncoding::Floats,
        value_count: 24,
    },
    MeterSpec {
        id: 3,
        arguments: NO_ARGS,
        encoding: MeterEncoding::Floats,
        value_count: 22,
    },
    MeterSpec {
        id: 4,
        arguments: NO_ARGS,
        encoding: MeterEncoding::Floats,
        value_count: 56,
    },
    MeterSpec {
        id: 5,
        arguments: CHANNEL_GROUP_ARGS,
        encoding: MeterEncoding::Floats,
        value_count: 0,
    },
    MeterSpec {
        id: 6,
        arguments: CHANNEL_ARG,
        encoding: MeterEncoding::Floats,
        value_count: 4,
    },
    MeterSpec {
        id: 7,
        arguments: NO_ARGS,
        encoding: MeterEncoding::Floats,
        value_count: 16,
    },
    MeterSpec {
        id: 8,
        arguments: NO_ARGS,
        encoding: MeterEncoding::Floats,
        value_count: 6,
    },
    MeterSpec {
        id: 9,
        arguments: NO_ARGS,
        encoding: MeterEncoding::Floats,
        value_count: 32,
    },
    MeterSpec {
        id: 10,
        arguments: NO_ARGS,
        encoding: MeterEncoding::Floats,
        value_count: 32,
    },
    MeterSpec {
        id: 11,
        arguments: NO_ARGS,
        encoding: MeterEncoding::Floats,
        value_count: 5,
    },
    MeterSpec {
        id: 12,
        arguments: NO_ARGS,
        encoding: MeterEncoding::Floats,
        value_count: 4,
    },
    MeterSpec {
        id: 13,
        arguments: NO_ARGS,
        encoding: MeterEncoding::Floats,
        value_count: 48,
    },
    MeterSpec {
        id: 14,
        arguments: NO_ARGS,
        encoding: MeterEncoding::Floats,
        value_count: 80,
    },
    MeterSpec {
        id: 15,
        arguments: NO_ARGS,
        encoding: MeterEncoding::PackedI16,
        value_count: 100,
    },
    MeterSpec {
        id: 16,
        arguments: NO_ARGS,
        encoding: MeterEncoding::PackedI16,
        value_count: 96,
    },
];

#[derive(Debug, Clone, PartialEq)]
pub struct MeterData {
    pub alias: String,
    pub id: u8,
    pub values: Vec<f32>,
}

pub fn request(id: u8, arguments: &[i32]) -> Result<OscMessage, OscCodecError> {
    let spec = METERS
        .get(id as usize)
        .ok_or(OscCodecError::InvalidAddress)?;
    if arguments.len() != spec.arguments.len() {
        return Err(OscCodecError::InvalidTypeTags);
    }
    let mut args = vec![OscArgument::String(format!("/meters/{id}"))];
    args.extend(arguments.iter().copied().map(OscArgument::Int));
    Ok(OscMessage::new("/meters", args))
}

pub fn decode(message: &OscMessage, id: u8) -> Result<MeterData, OscCodecError> {
    let spec = METERS
        .get(id as usize)
        .ok_or(OscCodecError::InvalidAddress)?;
    let values = match spec.encoding {
        MeterEncoding::Floats => meter_floats(message)?,
        MeterEncoding::PackedI16 => packed_i16_levels(message)?,
    };
    if spec.value_count != 0 && values.len() < spec.value_count {
        return Err(OscCodecError::Truncated);
    }
    Ok(MeterData {
        alias: message.address.clone(),
        id,
        values,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defines_every_meter_id() {
        assert_eq!(METERS.len(), METER_COUNT);
        assert!(
            METERS
                .iter()
                .enumerate()
                .all(|(id, spec)| id == spec.id as usize)
        );
        assert!(request(5, &[3, 1]).is_ok());
        assert!(request(17, &[]).is_err());
    }
}
