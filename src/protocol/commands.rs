use super::catalog::is_phantom_path;
use super::codec::{OscArgument, OscCodecError, OscMessage};

pub fn query(path: &str) -> Result<OscMessage, OscCodecError> {
    validate(path)?;
    Ok(OscMessage::query(path))
}

pub fn set(path: &str, arguments: Vec<OscArgument>) -> Result<OscMessage, OscCodecError> {
    validate(path)?;
    if arguments.is_empty() {
        return Err(OscCodecError::InvalidTypeTags);
    }
    Ok(OscMessage::new(path, arguments))
}

pub fn action(path: &str, arguments: Vec<OscArgument>) -> Result<OscMessage, OscCodecError> {
    set(path, arguments)
}

pub fn node(path: &str) -> Result<OscMessage, OscCodecError> {
    validate(path)?;
    Ok(OscMessage::new(
        "/node",
        vec![OscArgument::String(path.trim_start_matches('/').to_owned())],
    ))
}

pub fn set_node(data: impl Into<String>) -> OscMessage {
    OscMessage::new("/", vec![OscArgument::String(data.into())])
}

pub fn xremote() -> OscMessage {
    OscMessage::query("/xremote")
}

pub fn subscribe(path: &str, time_factor: i32) -> Result<OscMessage, OscCodecError> {
    validate(path)?;
    Ok(OscMessage::new(
        "/subscribe",
        vec![path.into(), time_factor.into()],
    ))
}

pub fn format_subscribe(
    alias: &str,
    commands: &[String],
    first: i32,
    last: i32,
    time_factor: i32,
) -> Result<OscMessage, OscCodecError> {
    validate(alias)?;
    if commands.is_empty() {
        return Err(OscCodecError::InvalidTypeTags);
    }
    let mut arguments = Vec::with_capacity(commands.len() + 4);
    arguments.push(alias.into());
    for command in commands {
        validate(command)?;
        arguments.push(command.clone().into());
    }
    arguments.extend([first.into(), last.into(), time_factor.into()]);
    Ok(OscMessage::new("/formatsubscribe", arguments))
}

pub fn batch_subscribe(
    alias: &str,
    meter_path: &str,
    first: i32,
    second: i32,
    time_factor: i32,
) -> Result<OscMessage, OscCodecError> {
    if !meter_path.starts_with("/meters/") {
        return Err(OscCodecError::InvalidAddress);
    }
    Ok(OscMessage::new(
        "/batchsubscribe",
        vec![
            alias.into(),
            meter_path.into(),
            first.into(),
            second.into(),
            time_factor.into(),
        ],
    ))
}

pub fn renew(alias: Option<&str>) -> OscMessage {
    OscMessage::new(
        "/renew",
        alias.map_or_else(Vec::new, |alias| vec![alias.into()]),
    )
}

pub fn unsubscribe(alias: Option<&str>) -> OscMessage {
    OscMessage::new(
        "/unsubscribe",
        alias.map_or_else(Vec::new, |alias| vec![alias.into()]),
    )
}

fn validate(path: &str) -> Result<(), OscCodecError> {
    if !path.starts_with('/') || is_phantom_path(path) {
        Err(OscCodecError::InvalidAddress)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_all_subscription_forms() {
        assert_eq!(subscribe("/ch/01/mix/on", 2).unwrap().arguments.len(), 2);
        assert_eq!(
            format_subscribe("/m", &["/ch/**/mix/on".into()], 1, 32, 10)
                .unwrap()
                .arguments
                .len(),
            5
        );
        assert_eq!(
            batch_subscribe("/m", "/meters/0", 0, 0, 1)
                .unwrap()
                .arguments
                .len(),
            5
        );
        assert!(renew(None).arguments.is_empty());
        assert!(unsubscribe(None).arguments.is_empty());
    }

    #[test]
    fn phantom_power_has_no_command_constructor() {
        assert!(query("/headamp/000/phantom").is_err());
        assert!(set("/headamp/000/phatom", vec![1.into()]).is_err());
    }
}
