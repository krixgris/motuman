//! Command-line argument parsing and IPv4 endpoint types.

use crate::motu;
use clap::Parser;
use serde::Deserialize;
use std::fmt;

/// An IPv4 address stored as four octets.
///
/// Parsing via [`FromStr`](std::str::FromStr) returns an error when the input does not consist of
/// four dot-separated `u8` values. Converting with [`From<&str>`] falls back to `0.0.0.0` on
/// invalid input.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Default)]
pub struct IpAddress {
    octets: [u8; 4],
}
impl std::str::FromStr for IpAddress {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let octets: Vec<&str> = s.split('.').collect();

        if octets.len() != 4 {
            return Err(String::from("Invalid IP address format"));
        }

        let mut ip = IpAddress { octets: [0; 4] };

        for (i, octet) in octets.iter().enumerate() {
            match octet.parse::<u8>() {
                Ok(value) => ip.octets[i] = value,
                Err(_) => return Err(String::from("Invalid IP address format")),
            }
        }

        Ok(ip)
    }
}

impl std::convert::From<&str> for IpAddress {
    fn from(ip: &str) -> Self {
        let octets: Vec<&str> = ip.split('.').collect();
        if octets.len() != 4 {
            return IpAddress { octets: [0; 4] };
        }

        let mut ip = IpAddress { octets: [0; 4] };

        for (i, octet) in octets.iter().enumerate() {
            match octet.parse::<u8>() {
                Ok(value) => ip.octets[i] = value,
                Err(_) => return IpAddress { octets: [0; 4] },
            }
        }
        ip
    }
}

impl fmt::Display for IpAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}.{}.{}.{}",
            self.octets[0], self.octets[1], self.octets[2], self.octets[3]
        )
    }
}

/// An IPv4 address paired with a port number.
///
/// Parsing via [`FromStr`](std::str::FromStr) accepts `"ip"` or `"ip:port"`, defaulting the port
/// to `8000` when omitted. Converting with [`From<&str>`] falls back to `0.0.0.0:8000` on invalid
/// input.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Default)]
pub struct IpEndpoint {
    /// Target IPv4 address.
    pub address: IpAddress,
    /// Target port number.
    pub port: u16,
}

impl fmt::Display for IpEndpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.address, self.port)
    }
}

impl IpEndpoint {
    /// Parses an endpoint string (`"ip"` or `"ip:port"`) into an [`IpEndpoint`].
    ///
    /// Defaults the port to `8000` if omitted.
    ///
    /// # Panics
    ///
    /// Panics if `address` is not a valid IPv4 endpoint string.
    pub fn new(address: String) -> Self {
        address.parse::<IpEndpoint>().unwrap()
    }
}

impl std::str::FromStr for IpEndpoint {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split(':').collect();

        if parts.len() > 2 {
            return Err(String::from("Invalid IP endpoint format"));
        }

        let address = match parts[0].parse::<IpAddress>() {
            Ok(value) => value,
            Err(e) => return Err(e),
        };

        let port = match parts.get(1) {
            Some(port_str) => match port_str.parse::<u16>() {
                Ok(value) => value,
                Err(_) => return Err(String::from("Invalid port number format")),
            },
            None => 8000,
        };

        Ok(IpEndpoint { address, port })
    }
}

impl std::convert::From<&str> for IpEndpoint {
    fn from(ip: &str) -> Self {
        let parts: Vec<&str> = ip.split(':').collect();

        if parts.len() > 2 {
            return IpEndpoint {
                address: IpAddress { octets: [0; 4] },
                port: 8000,
            };
        }

        let address = match parts[0].parse::<IpAddress>() {
            Ok(value) => value,
            Err(_) => {
                return IpEndpoint {
                    address: IpAddress { octets: [0; 4] },
                    port: 8000,
                }
            }
        };

        let port = match parts.get(1) {
            Some(port_str) => match port_str.parse::<u16>() {
                Ok(value) => value,
                Err(_) => {
                    return IpEndpoint {
                        address: IpAddress { octets: [0; 4] },
                        port: 8000,
                    }
                }
            },
            None => 8000,
        };

        IpEndpoint { address, port }
    }
}

/// A compact per-channel command parsed from slash-separated CLI arguments.
///
/// Supported formats (verbs are matched case-insensitively):
/// - `<channel>/v/<volume>` or `<channel>/vol/<volume>` — set fader volume ([`motu::MotuCommand::Volume`])
/// - `<channel>/s/<aux>/<value>` or `<channel>/send/<aux>/<value>` — set aux send ([`motu::MotuCommand::Send`])
/// - `<channel>/m`, `<channel>/mute`, `<channel>/m/1`, `<channel>/m/true`, `<channel>/m/on` — mute channel ([`motu::MotuCommand::Mute`])
/// - `<channel>/u`, `<channel>/unmute`, `<channel>/m/0`, `<channel>/m/false`, `<channel>/m/off` — unmute channel ([`motu::MotuCommand::Unmute`])
#[derive(Debug, Clone, PartialEq)]
pub struct CliCommand(pub motu::MotuCommand);

impl From<CliCommand> for motu::MotuCommand {
    fn from(cmd: CliCommand) -> Self {
        cmd.0
    }
}

impl fmt::Display for CliCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for CliCommand {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        let parts: Vec<&str> = trimmed.split('/').collect();
        if parts.len() < 2 {
            return Err(format!(
                "Invalid command '{s}': expected '<channel>/<verb>[/<args>...]' (e.g. '2/v/1.0', '2/s/1/0.5', '4/m', '4/u')"
            ));
        }

        let channel_num = parts[0]
            .parse::<i32>()
            .map_err(|_| format!("Invalid channel number '{}' in command '{s}'", parts[0]))?;
        let channel = motu::channel::Channel::new(channel_num, motu::channel::ChannelType::Chan);
        let verb = parts[1].to_ascii_lowercase();

        let command = match verb.as_str() {
            "v" | "vol" | "volume" => {
                if parts.len() != 3 {
                    return Err(format!(
                        "Invalid volume command '{s}': expected '<channel>/v/<volume>'"
                    ));
                }
                let volume = parts[2]
                    .parse::<f32>()
                    .ok()
                    .filter(|v| v.is_finite())
                    .ok_or_else(|| format!("Invalid volume value '{}' in command '{s}'", parts[2]))?;
                motu::MotuCommand::Volume { channel, volume }
            }
            "s" | "send" => {
                if parts.len() != 4 {
                    return Err(format!(
                        "Invalid send command '{s}': expected '<channel>/s/<aux>/<value>'"
                    ));
                }
                let aux_num = parts[2].parse::<i32>().map_err(|_| {
                    format!("Invalid aux channel number '{}' in command '{s}'", parts[2])
                })?;
                let value = parts[3]
                    .parse::<f32>()
                    .ok()
                    .filter(|v| v.is_finite())
                    .ok_or_else(|| format!("Invalid send value '{}' in command '{s}'", parts[3]))?;
                motu::MotuCommand::Send {
                    channel,
                    aux_channel: motu::channel::Channel::new(
                        aux_num,
                        motu::channel::ChannelType::Aux,
                    ),
                    value,
                }
            }
            "m" | "mute" => match parts.len() {
                2 => motu::MotuCommand::Mute(channel),
                3 => match parts[2].to_ascii_lowercase().as_str() {
                    "1" | "true" | "on" => motu::MotuCommand::Mute(channel),
                    "0" | "false" | "off" => motu::MotuCommand::Unmute(channel),
                    other => {
                        return Err(format!(
                            "Invalid mute state '{other}' in command '{s}': expected 1/0, true/false, or on/off"
                        ));
                    }
                },
                _ => {
                    return Err(format!(
                        "Invalid mute command '{s}': expected '<channel>/m' or '<channel>/m/<1|0>'"
                    ));
                }
            },
            "u" | "unmute" => {
                if parts.len() != 2 {
                    return Err(format!(
                        "Invalid unmute command '{s}': expected '<channel>/u'"
                    ));
                }
                motu::MotuCommand::Unmute(channel)
            }
            _ => {
                return Err(format!(
                    "Unknown verb '{}' in command '{s}': expected v/vol, s/send, m/mute, or u/unmute",
                    parts[1]
                ));
            }
        };

        Ok(CliCommand(command))
    }
}

/// Command-line arguments accepted by the `motuman` binary.
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Path to the TOML configuration file.
    #[arg(long, default_value = "./motu_config.toml")]
    pub config: String,
    /// Enable (`true`, unmute) or disable (`false`, mute) all configured monitor groups.
    #[arg(short, long)]
    pub monitor: Option<bool>,
    /// Target channel number, used with `--vol` and/or `--aux-channel`.
    #[arg(short, long)]
    pub channel: Option<i32>,
    /// Fader volume level for `--channel`.
    #[arg(long = "vol")]
    pub volume: Option<f32>,
    /// Target MOTU IPv4 endpoint (`IP` or `IP:PORT`), overriding `[network].ip_address`.
    #[arg(long = "ip")]
    pub ip_address: Option<IpEndpoint>,
    /// Port number option. Note: [`Config::build`](crate::config::Config::build) currently uses
    /// the port from `--ip` or `[network].ip_address` instead of this field.
    #[arg(long = "port", default_value = "8000")]
    pub port: Option<u16>,
    /// Print configured channels, auxiliary channels, and monitor groups.
    #[arg(short, long)]
    pub list_channels: bool,
    /// Target auxiliary channel number for a send (requires `--channel`).
    #[arg(short, long)]
    pub aux_channel: Option<i32>,
    /// Aux send level used with `--channel` and `--aux-channel` (defaults to `0.0` if omitted).
    #[arg(short, long)]
    pub send_amount: Option<f32>,
    /// Initialize configured channels, aux sends, and monitor groups.
    #[arg(short, long)]
    pub init: bool,
    /// Verbose output flag (currently parsed but unused).
    #[arg(short, long)]
    pub verbose: bool,
    /// Compact per-channel commands (e.g. `2/v/1.0`, `2/s/1/0.5`, `4/m`, `4/u`).
    #[arg(value_name = "COMMAND")]
    pub commands: Vec<CliCommand>,
}

impl Args {
    /// Parses command-line arguments from the current process environment.
    pub fn init() -> Self {
        Self::parse()
    }

    /// Returns a clone of the configured TOML file path.
    pub fn config_file_name(&self) -> String {
        self.config.clone()
    }

    /// Converts the parsed CLI flags into an ordered list of [`motu::MotuCommand`] values.
    ///
    /// Commands are emitted in the order: `Init`, `EnableMonitoring`/`DisableMonitoring`, `Send`,
    /// `Volume`, any positional compact [`Self::commands`] in argument order, and `PrintSettings`.
    /// Flag-based `Send` and `Volume` are only emitted when `channel` is also set (`Send`
    /// additionally requires `aux_channel`, defaulting its value to `0.0`).
    pub fn motu_commands(&self) -> Vec<motu::MotuCommand> {
        let mut motu_commands: Vec<motu::MotuCommand> = vec![];

        let init = self.init;
        if init {
            motu_commands.push(motu::MotuCommand::Init);
        }

        if let Some(true) = self.monitor {
            motu_commands.push(motu::MotuCommand::EnableMonitoring);
        } else if let Some(false) = self.monitor {
            motu_commands.push(motu::MotuCommand::DisableMonitoring);
        }
        let channel = self.channel;
        let send_to_channel = self.aux_channel;
        let send_amount = self.send_amount;
        let volume = self.volume;

        if let (Some(channel), Some(send_to_channel)) = (channel, send_to_channel) {
            motu_commands.push(motu::MotuCommand::Send {
                channel: motu::channel::Channel::new(channel, motu::channel::ChannelType::Chan),
                aux_channel: motu::channel::Channel::new(
                    send_to_channel,
                    motu::channel::ChannelType::Aux,
                ),
                value: send_amount.unwrap_or(0.0),
            })
        }

        if let (Some(channel), Some(volume)) = (channel, volume) {
            motu_commands.push(motu::MotuCommand::Volume {
                channel: motu::channel::Channel::new(channel, motu::channel::ChannelType::Chan),
                volume,
            })
        }

        motu_commands.extend(self.commands.iter().map(|cmd| cmd.0.clone()));

        let list_channels = self.list_channels;
        if list_channels {
            motu_commands.push(motu::MotuCommand::PrintSettings);
        }

        motu_commands
    }
}
