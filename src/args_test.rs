//! Unit tests for [`crate::args`].

#[cfg(test)]
mod tests {
    // use super::*;
    use crate::args::{Args, CliCommand, IpEndpoint};
    use crate::*;
    use clap::Parser;

    #[test]
    fn test_config_file_name() {
        let args = Args {
            config: String::from("test_config.toml"),
            monitor: None,
            channel: None,
            volume: None,
            ip_address: None,
            port: None,
            list_channels: false,
            aux_channel: None,
            send_amount: None,
            init: false,
            verbose: false,
            commands: vec![],
        };
        assert_eq!(args.config_file_name(), "test_config.toml");
    }

    #[test]
    fn test_motu_commands() {
        let args = Args {
            config: String::from("test_config.toml"),
            monitor: Some(true),
            channel: Some(1),
            volume: Some(0.5),
            ip_address: None,
            port: Some(8000),
            list_channels: true,
            aux_channel: Some(2),
            send_amount: Some(0.3),
            init: true,
            verbose: false,
            commands: vec![],
        };
        let mut expected_commands = vec![
            motu::MotuCommand::Init,
            motu::MotuCommand::EnableMonitoring,
            motu::MotuCommand::Send {
                channel: motu::channel::Channel::new(1, motu::channel::ChannelType::Chan),
                aux_channel: motu::channel::Channel::new(2, motu::channel::ChannelType::Aux),
                value: 0.3,
            },
            motu::MotuCommand::Volume {
                channel: motu::channel::Channel::new(1, motu::channel::ChannelType::Chan),
                volume: 0.5,
            },
            motu::MotuCommand::PrintSettings,
        ];
        println!("Commands: \n{:?}", args.motu_commands());
        println!("Expected commands: \n{:?}", expected_commands);
        assert_eq!(args.motu_commands(), expected_commands);

        let args = Args {
            config: String::from("test_config.toml"),
            monitor: Some(false),
            channel: Some(1),
            volume: Some(0.5),
            ip_address: None,
            port: Some(8000),
            list_channels: false,
            aux_channel: Some(2),
            send_amount: Some(0.3),
            init: false,
            verbose: false,
            commands: vec![],
        };
        expected_commands = vec![
            motu::MotuCommand::DisableMonitoring,
            motu::MotuCommand::Send {
                channel: motu::channel::Channel::new(1, motu::channel::ChannelType::Chan),
                aux_channel: motu::channel::Channel::new(2, motu::channel::ChannelType::Aux),
                value: 0.3,
            },
            motu::MotuCommand::Volume {
                channel: motu::channel::Channel::new(1, motu::channel::ChannelType::Chan),
                volume: 0.5,
            },
        ];
        println!("Commands: \n{:?}", args.motu_commands());
        println!("Expected commands: \n{:?}", expected_commands);
        assert_eq!(args.motu_commands(), expected_commands);
    }

    #[test]
    fn test_ip_address_only() {
        let args = Args {
            config: String::from("test_config.toml"),
            monitor: None,
            channel: None,
            volume: None,
            ip_address: Some(IpEndpoint::from("192.168.1.2")),
            port: Some(8000),
            list_channels: false,
            aux_channel: None,
            send_amount: None,
            init: false,
            verbose: false,
            commands: vec![],
        };
        assert_eq!(args.ip_address.unwrap().address.to_string(), "192.168.1.2");

        let args = Args {
            config: String::from("test_config.toml"),
            monitor: None,
            channel: None,
            volume: None,
            ip_address: Some(IpEndpoint::from("192.168.1.2:9000")),
            port: Some(8000),
            list_channels: false,
            aux_channel: None,
            send_amount: None,
            init: false,
            verbose: false,
            commands: vec![],
        };
        assert_eq!(args.ip_address.unwrap().address.to_string(), "192.168.1.2");

        let args = Args {
            config: String::from("test_config.toml"),
            monitor: None,
            channel: None,
            volume: None,
            ip_address: Some(IpEndpoint::from("192.168.256.2:9000")),
            port: Some(8000),
            list_channels: false,
            aux_channel: None,
            send_amount: None,
            init: false,
            verbose: false,
            commands: vec![],
        };
        assert_ne!(
            args.ip_address.unwrap().address.to_string(),
            "192.168.256.2"
        );
    }

    #[test]
    fn test_parse_multiple_channel_cli_commands() {
        let args = Args::try_parse_from([
            "motuman",
            "--ip",
            "192.168.1.167:9998",
            "2/v/1.0",
            "2/s/1/0.5",
            "4/vol/0.0",
            "3/m",
            "5/u",
            "6/m/0",
            "7/M/true",
        ])
        .unwrap();

        assert_eq!(args.ip_address.unwrap().to_string(), "192.168.1.167:9998");
        assert_eq!(
            args.motu_commands(),
            vec![
                motu::MotuCommand::Volume {
                    channel: motu::channel::Channel::new(2, motu::channel::ChannelType::Chan),
                    volume: 1.0,
                },
                motu::MotuCommand::Send {
                    channel: motu::channel::Channel::new(2, motu::channel::ChannelType::Chan),
                    aux_channel: motu::channel::Channel::new(1, motu::channel::ChannelType::Aux),
                    value: 0.5,
                },
                motu::MotuCommand::Volume {
                    channel: motu::channel::Channel::new(4, motu::channel::ChannelType::Chan),
                    volume: 0.0,
                },
                motu::MotuCommand::Mute(motu::channel::Channel::new(
                    3,
                    motu::channel::ChannelType::Chan
                )),
                motu::MotuCommand::Unmute(motu::channel::Channel::new(
                    5,
                    motu::channel::ChannelType::Chan
                )),
                motu::MotuCommand::Unmute(motu::channel::Channel::new(
                    6,
                    motu::channel::ChannelType::Chan
                )),
                motu::MotuCommand::Mute(motu::channel::Channel::new(
                    7,
                    motu::channel::ChannelType::Chan
                )),
            ]
        );
    }

    #[test]
    fn test_cli_commands_combined_with_flags() {
        let args = Args::try_parse_from([
            "motuman",
            "--init",
            "--channel",
            "1",
            "--vol",
            "0.8",
            "2/send/4/0.25",
            "3/mute",
            "4/unmute",
            "--list-channels",
        ])
        .unwrap();

        assert_eq!(
            args.motu_commands(),
            vec![
                motu::MotuCommand::Init,
                motu::MotuCommand::Volume {
                    channel: motu::channel::Channel::new(1, motu::channel::ChannelType::Chan),
                    volume: 0.8,
                },
                motu::MotuCommand::Send {
                    channel: motu::channel::Channel::new(2, motu::channel::ChannelType::Chan),
                    aux_channel: motu::channel::Channel::new(4, motu::channel::ChannelType::Aux),
                    value: 0.25,
                },
                motu::MotuCommand::Mute(motu::channel::Channel::new(
                    3,
                    motu::channel::ChannelType::Chan
                )),
                motu::MotuCommand::Unmute(motu::channel::Channel::new(
                    4,
                    motu::channel::ChannelType::Chan
                )),
                motu::MotuCommand::PrintSettings,
            ]
        );
    }

    #[test]
    fn test_invalid_cli_commands_return_errors() {
        for invalid in [
            "",
            "2",
            "abc/v/1.0",
            "2/v",
            "2/v/not_a_float",
            "2/v/NaN",
            "2/v/inf",
            "2/v/1.0/extra",
            "2/s/1",
            "2/s/aux/0.5",
            "2/s/1/NaN",
            "2/m/maybe",
            "2/m/1/extra",
            "2/u/1",
            "2/pan/0.5",
        ] {
            assert!(
                invalid.parse::<CliCommand>().is_err(),
                "expected '{invalid}' to fail parsing"
            );
        }

        assert!(Args::try_parse_from(["motuman", "2/invalid/1.0"]).is_err());
    }
}
