//! Types representing MOTU mixer channels, auxiliary buses, and monitor groups.

use std::fmt::Display;

/// Category of a MOTU mixer channel as used in OSC and HTTP datastore paths.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum ChannelType {
    /// Auxiliary bus (`"aux"`).
    Aux,
    /// Input or mixer channel (`"chan"`).
    Chan,
    /// Monitor group (`"group"`).
    Group,
}

impl Display for ChannelType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let channel_type = match self {
            ChannelType::Aux => "aux",
            ChannelType::Chan => "chan",
            ChannelType::Group => "group",
        };
        write!(f, "{}", channel_type)
    }
}

/// Identifies a MOTU mixer channel by its numeric index and [`ChannelType`].
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Channel {
    channel_number: i32,
    channel_type: ChannelType,
}

impl Channel {
    /// Creates a new [`Channel`] with the given index and [`ChannelType`].
    pub fn new(arg: i32, channel_type: ChannelType) -> Channel {
        Channel {
            channel_number: arg,
            channel_type,
        }
    }

    /// Returns the numeric channel index.
    pub fn channel_number(&self) -> i32 {
        self.channel_number
    }

    /// Returns a reference to the channel's [`ChannelType`].
    pub fn channel_type(&self) -> &ChannelType {
        &self.channel_type
    }
}

impl Display for Channel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{type}({number})", type = self.channel_type, number = self.channel_number)
    }
}
