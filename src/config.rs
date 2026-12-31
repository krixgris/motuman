//! TOML configuration structs and loader.

use serde::Deserialize;
use serde_with::{serde_as, DisplayFromStr};
use std::collections::HashMap;
use std::error::Error;
use std::fs;

use crate::motu::MotuCommand;

use crate::args::IpEndpoint;

/// Deserializable representation of a MIDI-mapped command.
///
/// Note that [`Config`] currently deserializes MIDI mapping tables directly into [`MotuCommand`]
/// via `FromStr`.
#[derive(Debug, Deserialize)]
pub enum MidiCommand {
    /// Volume command targeting a channel index.
    #[serde(rename = "vol")]
    Vol(usize),
    /// Aux send command targeting `(channel, aux_channel)` indices.
    #[serde(rename = "send")]
    Send(usize, usize),
    /// Initialize channels, sends, and monitor groups.
    Init,
    /// Enable monitoring.
    MonitorOn,
    /// Disable monitoring.
    MonitorOff,
}

/// MIDI device settings loaded from the `[midi_config]` TOML section.
#[derive(Debug, Deserialize, Clone)]
pub struct MidiConfig {
    /// Substring used to match the MIDI input port name (case-insensitive).
    pub input: String,
    /// Configured MIDI output port name.
    pub output: String,
    /// 1-based MIDI channel number (`1..=16`).
    pub midi_channel: u8,
}

/// Network settings loaded from the `[network]` TOML section.
#[serde_as]
#[derive(Debug, Deserialize)]
pub struct NetworkConfig {
    /// Default target MOTU IPv4 address and port.
    #[serde_as(as = "DisplayFromStr")]
    pub ip_address: IpEndpoint,
}

/// Top-level configuration loaded from a TOML file.
#[serde_as]
#[derive(Debug, Deserialize)]
pub struct Config {
    /// Effective target endpoint, populated by [`Config::build`] from `arg_ip` or
    /// [`NetworkConfig::ip_address`].
    // #[serde_as(as = "DisplayFromStr")]
    #[serde(skip)]
    pub ip_address: IpEndpoint,
    /// `[network]` configuration section.
    pub network: NetworkConfig,
    /// Mapping of auxiliary channel indices to display names (`[aux_channels]`).
    #[serde_as(as = "HashMap<DisplayFromStr, _>")]
    pub aux_channels: HashMap<usize, String>,
    /// Mapping of channel indices to display names (`[channels]`).
    #[serde_as(as = "HashMap<DisplayFromStr, _>")]
    pub channels: HashMap<usize, String>,
    /// Mapping of monitor group indices to display names (`[monitor_groups]`).
    #[serde_as(as = "HashMap<DisplayFromStr, _>")]
    pub monitor_groups: HashMap<usize, String>,
    /// Optional `[midi_config]` section.
    pub midi_config: Option<MidiConfig>,
    /// Mapping of MIDI Control Change numbers to [`MotuCommand`] values (`[midi_mapping_cc]`).
    #[serde_as(as = "HashMap<DisplayFromStr, DisplayFromStr>")]
    pub midi_mapping_cc: HashMap<usize, MotuCommand>,
    /// Mapping of MIDI Note On numbers to [`MotuCommand`] values (`[midi_mapping_note_on]`).
    #[serde_as(as = "HashMap<DisplayFromStr, DisplayFromStr>")]
    pub midi_mapping_note_on: HashMap<usize, MotuCommand>,
    /// Mapping of MIDI Note Off numbers to [`MotuCommand`] values (`[midi_mapping_note_off]`).
    #[serde_as(as = "HashMap<DisplayFromStr, DisplayFromStr>")]
    pub midi_mapping_note_off: HashMap<usize, MotuCommand>,
}

impl Config {
    /// Reads and parses the TOML configuration file at `file_name`.
    ///
    /// Sets [`Config::ip_address`] to `arg_ip` when provided, otherwise falling back to
    /// `config.network.ip_address`.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be read or fails to deserialize as valid TOML.
    pub fn build(file_name: String, arg_ip: Option<IpEndpoint>) -> Result<Config, Box<dyn Error>> {
        let config_file = fs::read_to_string(dbg!(file_name))?;

        let mut config: Config = toml::from_str(&config_file)?;

        if let Some(ip) = arg_ip {
            config.ip_address = ip;
        } else {
            config.ip_address = config.network.ip_address;
        }

        Ok(config)
    }
}
