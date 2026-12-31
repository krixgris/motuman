//! Library for controlling MOTU audio interfaces over OSC (UDP) and HTTP (`/datastore`).
//!
//! Configuration is loaded from a TOML file via [`config::Config`], and commands are represented
//! by [`motu::MotuCommand`] and dispatched through [`motu::Motu`].

/// Command-line argument parsing and IPv4 endpoint types.
pub mod args;
/// Unit tests for command-line argument parsing in [`args`].
pub mod args_test;
/// TOML configuration structs and loader.
pub mod config;
/// MIDI message classification, value scaling, and throttling utilities.
pub mod midi;
/// MOTU mixer client, command definitions, and OSC/HTTP encoding.
pub mod motu;

#[cfg(test)]
mod tests {
    use crate::{
        args::IpEndpoint,
        config::{Config, NetworkConfig},
        motu::{channel::Channel, channel::ChannelType, Motu, MotuCommand},
    };
    use std::{collections::HashMap, error::Error};

    fn get_mock_config() -> Config {
        let mut mock_config = Config {
            network: NetworkConfig {
                ip_address: IpEndpoint::from("127.0.0.1:8000"),
            },
            ip_address: IpEndpoint::from("127.0.0.1:8000"),
            aux_channels: HashMap::new(),
            channels: HashMap::new(),
            monitor_groups: HashMap::new(),
            midi_config: None,
            midi_mapping_cc: HashMap::new(),
            midi_mapping_note_on: HashMap::new(),
            midi_mapping_note_off: HashMap::new(),
        };
        mock_config.aux_channels.insert(1, String::from("Aux 1"));
        mock_config.channels.insert(1, String::from("Channel 1"));
        mock_config
            .monitor_groups
            .insert(1, String::from("Monitor Group 1"));
        mock_config
    }

    #[test]
    fn test_enable_monitoring() -> Result<(), Box<dyn Error>> {
        let mock_config = get_mock_config();
        let motu = Motu::new("127.0.0.1", "8000", &mock_config)?;
        let commands: Vec<MotuCommand> = vec![MotuCommand::EnableMonitoring];
        motu.run(&commands)?;
        // Add assertions here to check that monitoring is enabled
        Ok(())
    }

    #[test]
    fn test_disable_monitoring() -> Result<(), Box<dyn Error>> {
        let mock_config = get_mock_config();
        let motu = Motu::new("127.0.0.1", "8000", &mock_config)?;
        let commands: Vec<MotuCommand> = vec![MotuCommand::DisableMonitoring];
        motu.run(&commands)?;
        // Add assertions here to check that monitoring is disabled
        Ok(())
    }

    #[test]
    fn test_print_settings() -> Result<(), Box<dyn Error>> {
        let mock_config = get_mock_config();
        let motu = Motu::new("127.0.0.1", "8000", &mock_config)?;
        let commands: Vec<MotuCommand> = vec![MotuCommand::PrintSettings];
        motu.run(&commands)?;
        // Add assertions here to check that settings are printed
        Ok(())
    }

    #[test]
    fn test_volume() -> Result<(), Box<dyn Error>> {
        let mock_config = get_mock_config();
        let motu = Motu::new("127.0.0.1", "8000", &mock_config)?;
        motu.send(MotuCommand::Volume {
            channel: Channel::new(1, ChannelType::Chan),
            volume: 1.0,
        })?;
        // Add assertions here to check that volume is set correctly
        Ok(())
    }

    #[test]
    fn test_send() -> Result<(), Box<dyn Error>> {
        let mock_config = get_mock_config();
        let motu = Motu::new("127.0.0.1", "8000", &mock_config)?;
        motu.send(MotuCommand::Send {
            channel: Channel::new(1, ChannelType::Chan),
            aux_channel: Channel::new(1, ChannelType::Aux),
            value: 0.5,
        })?;
        // Add assertions here to check that send is set correctly
        Ok(())
    }

    #[test]
    fn test_send_returns_err_on_invalid_address() -> Result<(), Box<dyn Error>> {
        let mock_config = get_mock_config();
        let motu = Motu::new("127.0.0.1", "99999", &mock_config)?;
        let result = motu.send(MotuCommand::Volume {
            channel: Channel::new(1, ChannelType::Chan),
            volume: 1.0,
        });
        assert!(result.is_err());
        Ok(())
    }

    #[test]
    fn test_run_propagates_send_err() -> Result<(), Box<dyn Error>> {
        let mock_config = get_mock_config();
        let motu = Motu::new("127.0.0.1", "99999", &mock_config)?;
        let commands = vec![MotuCommand::Volume {
            channel: Channel::new(1, ChannelType::Chan),
            volume: 1.0,
        }];
        let result = motu.run(&commands);
        assert!(result.is_err());
        Ok(())
    }

    #[test]
    fn test_send_returns_err_when_no_osc_command() -> Result<(), Box<dyn Error>> {
        let mock_config = get_mock_config();
        let motu = Motu::new("127.0.0.1", "8000", &mock_config)?;
        let result = motu.send(MotuCommand::EnableMonitoring);
        assert!(result.is_err());
        Ok(())
    }

    #[test]
    fn test_run_returns_err_on_http_error_status() -> Result<(), Box<dyn Error>> {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept failed");
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            stream
                .write_all(b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\n\r\n")
                .expect("write failed");
            stream.flush().expect("flush failed");
        });

        let mock_config = get_mock_config();
        let motu = Motu::new(&format!("127.0.0.1:{port}"), "8000", &mock_config)?;
        let commands: Vec<MotuCommand> = (1..=10)
            .map(|ch| MotuCommand::Volume {
                channel: Channel::new(ch, ChannelType::Chan),
                volume: 0.5,
            })
            .collect();
        let result = motu.run(&commands);
        server.join().expect("server thread panicked");

        let err = result.expect_err("expected HTTP error status to return Err");
        assert!(err.to_string().contains("500"), "unexpected error: {err}");
        Ok(())
    }
}
