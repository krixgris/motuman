//! MOTU mixer client, command types, and OSC/HTTP dispatch.

use crate::config::Config;
use crate::motu::channel::Channel;
use crate::motu::channel::ChannelType;
use reqwest::{
    blocking::{Client, Response},
    header,
};
use rosc::OscMessage;
use rosc::OscPacket;
use rosc::OscType;
use std::collections::HashMap;
use std::error::Error;

pub use self::motucommand::MotuCommand;

/// Channel and channel-type abstractions for MOTU mixer endpoints.
pub mod channel;
/// Command enum and conversions to HTTP JSON, OSC messages, and config strings.
pub mod motucommand;

mod osc;

/// Helper trait for constructing an OSC message from an address and float value.
pub trait OscSender {
    /// Creates a new message targeting `address` with a single float `value`.
    fn new(address: &str, value: f32) -> Self;
}

impl OscSender for OscMessage {
    fn new(address: &str, value: f32) -> OscMessage {
        OscMessage {
            addr: address.to_string(),
            args: vec![OscType::Float(value)],
        }
    }
}

/// Client for sending mixer commands to a MOTU audio interface over OSC (UDP) and HTTP
/// (`/datastore`).
pub struct Motu {
    http_client_url: String,
    client: osc::OscClient,
    aux_channels: HashMap<usize, String>,
    channels: HashMap<usize, String>,
    monitor_groups: HashMap<usize, String>,
}

/// Builds a JSON object string from commands that have an HTTP datastore representation.
///
/// Commands for which [`MotuCommand::http_command`] returns `None` are skipped.
pub fn json_payload(commands: &[MotuCommand]) -> String {
    let payload = format!(
        "{{{}}}",
        commands
            .iter()
            .filter_map(|c| c.http_command())
            .collect::<Vec<String>>()
            .join(", ")
    );
    payload
}
impl Motu {
    /// Creates a new [`Motu`] client targeting `ip:port` for OSC and `http://{ip}/datastore` for
    /// HTTP batch updates, using channel metadata cloned from `config`.
    ///
    /// # Errors
    ///
    /// Returns an error if the local UDP socket for OSC cannot be bound.
    pub fn new(ip: &str, port: &str, config: &Config) -> Result<Motu, Box<dyn Error>> {
        let client = osc::OscClient::new(&format!("{}:{}", ip, port))?;
        let http_client_url = format!("http://{}/datastore", ip);
        Ok(Motu {
            http_client_url,
            client,
            aux_channels: config.aux_channels.clone(),
            channels: config.channels.clone(),
            monitor_groups: config.monitor_groups.clone(),
        })
    }

    /// Expands and dispatches a slice of [`MotuCommand`] values to the MOTU interface.
    ///
    /// Macro commands (`Init`, `EnableMonitoring`, `DisableMonitoring`, `ToggleSend`) are expanded
    /// into individual mixer commands and filtered to those with an OSC representation. Batches of
    /// 10 or more commands are sent via a single form-encoded HTTP `POST` (`json=...`) to
    /// `/datastore`; smaller batches are sent individually over UDP OSC.
    ///
    /// # Errors
    ///
    /// Returns an error if the HTTP batch request fails. Individual OSC send failures panic via
    /// `unwrap()`.
    // runs the vector of commands
    pub fn run(&self, commands: &[MotuCommand]) -> Result<(), Box<dyn Error>> {
        let mut processed_commands = Vec::new();
        for command in commands {
            processed_commands.extend(self.process_commands(command)?);
        }
        let commands: Vec<MotuCommand> = processed_commands
            .into_iter()
            .filter(|command| command.osc_command().is_some())
            .collect();
        if commands.len() >= 10 {
            let client = Client::new();

            let payload = json_payload(&commands);

            let mut headers = header::HeaderMap::new();
            headers.insert(
                "Content-Type",
                "application/x-www-form-urlencoded".parse().unwrap(),
            );
            // Send the POST request with JSON payload
            let response: Response = client
                .post(&self.http_client_url)
                .headers(headers)
                .body(format!("json={}", payload))
                .send()?;
            // Check if the request was successful
            if !response.status().is_success() {
                return Err(format!("Request failed with status: {}", response.status()).into());
            }
        } else {
            for command in commands {
                self.send(command)?;
            }
        }
        Ok(())
    }

    fn process_commands(&self, command: &MotuCommand) -> Result<Vec<MotuCommand>, Box<dyn Error>> {
        let mut commands: Vec<MotuCommand> = vec![];
        match command {
            MotuCommand::PrintSettings => {
                self.print_settings()?;
            }
            MotuCommand::EnableMonitoring => {
                for group_index in self.monitor_groups.keys() {
                    commands.push(MotuCommand::Unmute(Channel::new(
                        *group_index as i32,
                        ChannelType::Group,
                    )));
                }
            }
            MotuCommand::DisableMonitoring => {
                for group_index in self.monitor_groups.keys() {
                    commands.push(MotuCommand::Mute(Channel::new(
                        *group_index as i32,
                        ChannelType::Group,
                    )));
                }
            }
            MotuCommand::Init => {
                self.channels.iter().for_each(|(channel_index, _)| {
                    let command = MotuCommand::Volume {
                        channel: Channel::new(*channel_index as i32, ChannelType::Chan),
                        volume: 1.0,
                    };
                    commands.push(command);
                    self.aux_channels.iter().for_each(|(aux_channel_index, _)| {
                        let command = MotuCommand::Send {
                            channel: Channel::new(*channel_index as i32, ChannelType::Chan),
                            aux_channel: Channel::new(*aux_channel_index as i32, ChannelType::Aux),
                            value: 0.0,
                        };
                        commands.push(command);
                    });
                });
                self.monitor_groups.iter().for_each(|(group_index, _)| {
                    let command =
                        MotuCommand::Unmute(Channel::new(*group_index as i32, ChannelType::Group));
                    commands.push(command);
                });
            }
            MotuCommand::ToggleSend {
                active_sends,
                channel,
                aux_channels,
            } => {
                let channel_count = aux_channels.len();
                //println!("Active Sends: {:#b}", active_sends);
                (0..channel_count).for_each(|i| {
                    let mut channel_index_mask: u8 = 0b0000_0001;
                    channel_index_mask <<= i;
                    let value = (channel_index_mask & *active_sends) >> i;
                    //println!("{}: {}", aux_channels[i], value);
                    let command = MotuCommand::Send {
                        channel: *channel,
                        aux_channel: aux_channels[i],
                        value: value as f32,
                    };
                    commands.push(command);
                });
            }
            _ => {
                commands.push(command.clone());
            }
        }
        Ok(commands)
    }

    /// Prints sorted lists of configured channels, auxiliary channels, and monitor groups to
    /// stdout.
    pub fn print_settings(&self) -> Result<(), Box<dyn Error>> {
        let mut keys: Vec<_> = self.channels.keys().collect();
        keys.sort();
        println!("Channels:");
        for key in keys {
            println!("{}: {}", key, self.channels[key]);
        }
        let mut keys: Vec<_> = self.aux_channels.keys().collect();
        keys.sort();
        println!("Aux Channels:");
        for key in keys {
            println!("{}: {}", key, self.aux_channels[key]);
        }
        let mut keys: Vec<_> = self.monitor_groups.keys().collect();
        keys.sort();
        println!("Monitor Groups:");
        for key in keys {
            println!("{}: {}", key, self.monitor_groups[key]);
        }

        Ok(())
    }
    /// Encodes a single [`MotuCommand`] as an OSC message with a float argument and sends it over
    /// UDP.
    ///
    /// If the formatted value string cannot be parsed as `f32`, it defaults to `0.0`.
    ///
    /// # Errors
    ///
    /// Returns an error if `command` has no OSC representation.
    pub fn send(&self, command: MotuCommand) -> Result<(), Box<dyn Error>> {
        let (command, value) = match command.osc_command() {
            Some((command, value)) => (command, value),
            None => return Err("No message found".into()),
        };
        let message = OscMessage::new(&command, value.parse::<f32>()?);
        let packet = OscPacket::Message(message);
        self.client.send(packet)?;
        Ok(())
    }
}
