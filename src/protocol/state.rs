use std::collections::HashMap;
use std::sync::Arc;

use super::catalog::is_phantom_path;
use super::codec::{OscArgument, OscMessage};
use super::session::{X32Error, X32Event, X32Session};

#[derive(Debug, Clone, Default)]
pub struct X32State {
    values: HashMap<String, Vec<OscArgument>>,
    nodes: HashMap<String, String>,
    meters: HashMap<String, Vec<f32>>,
    showdump: String,
}

impl X32State {
    pub fn apply(&mut self, message: &OscMessage) {
        if is_phantom_path(&message.address) {
            return;
        }
        match message.address.as_str() {
            "/node" => {
                if let Some(OscArgument::String(data)) = message.arguments.first() {
                    let key = data
                        .split_whitespace()
                        .next()
                        .unwrap_or_default()
                        .to_owned();
                    self.nodes.insert(key, data.clone());
                }
            }
            "/showdump" => {
                if let Some(OscArgument::String(data)) = message.arguments.first() {
                    self.showdump.push_str(data);
                }
            }
            address if address.starts_with("/meters/") => {
                if let Some(OscArgument::Blob(blob)) = message.arguments.first() {
                    self.meters
                        .insert(address.to_owned(), decode_meter_blob(blob));
                }
            }
            _ => {
                self.values
                    .insert(message.address.clone(), message.arguments.clone());
            }
        }
    }

    pub fn values(&self, path: &str) -> Option<&[OscArgument]> {
        self.values.get(path).map(Vec::as_slice)
    }

    pub fn node(&self, path: &str) -> Option<&str> {
        self.nodes.get(path).map(String::as_str)
    }

    pub fn meters(&self, alias: &str) -> Option<&[f32]> {
        self.meters.get(alias).map(Vec::as_slice)
    }

    pub fn showdump(&self) -> &str {
        &self.showdump
    }

    pub fn clear_showdump(&mut self) {
        self.showdump.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &Vec<OscArgument>)> {
        self.values.iter()
    }

    pub async fn load_paths(
        &mut self,
        session: &X32Session,
        paths: &[String],
    ) -> Vec<(String, X32Error)> {
        let mut errors = Vec::new();
        for path in paths {
            match session.get(path).await {
                Ok(arguments) => {
                    self.values.insert(path.clone(), arguments);
                }
                Err(error) => errors.push((path.clone(), error)),
            }
        }
        errors
    }

    pub async fn run(
        &mut self,
        session: Arc<X32Session>,
        mut events: tokio::sync::broadcast::Receiver<X32Event>,
    ) -> Result<(), X32Error> {
        session.start()?;
        while let Ok(event) = events.recv().await {
            match event {
                X32Event::Message(message) => self.apply(&message),
                X32Event::MalformedPacket(_) => continue,
                X32Event::Disconnected(error) => return Err(X32Error::Io(error)),
            }
        }
        Err(X32Error::Disconnected)
    }
}

fn decode_meter_blob(blob: &[u8]) -> Vec<f32> {
    if blob.len() >= 4 {
        let count = u32::from_le_bytes(blob[..4].try_into().expect("four bytes")) as usize;
        if count > 0 && blob.len() >= 4 + count * 4 {
            return blob[4..4 + count * 4]
                .as_chunks::<4>()
                .0
                .iter()
                .map(|bytes| f32::from_le_bytes(*bytes))
                .collect();
        }
    }
    blob.as_chunks::<2>()
        .0
        .iter()
        .map(|bytes| i16::from_le_bytes(*bytes) as f32 / 256.0)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_scalar_node_meter_and_showdump_updates() {
        let mut state = X32State::default();
        state.apply(&OscMessage::new("/ch/01/mix/on", vec![1.into()]));
        state.apply(&OscMessage::new("/node", vec!["ch/01/mix 0.5\n".into()]));
        state.apply(&OscMessage::new("/showdump", vec!["#2.7#\n".into()]));
        state.apply(&OscMessage::new(
            "/showdump",
            vec!["ch/01 name Test\n".into()],
        ));
        assert_eq!(
            state.values("/ch/01/mix/on"),
            Some(&[OscArgument::Int(1)][..])
        );
        assert_eq!(state.node("ch/01/mix"), Some("ch/01/mix 0.5\n"));
        assert!(state.showdump().contains("name Test"));
    }

    #[test]
    fn ignores_phantom_updates() {
        let mut state = X32State::default();
        state.apply(&OscMessage::new("/headamp/000/phantom", vec![1.into()]));
        assert!(state.values("/headamp/000/phantom").is_none());
    }
}
