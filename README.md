# motuman

`motuman` is a Rust library and collection of command-line / MIDI utilities for controlling MOTU audio interfaces over OSC (UDP) and the MOTU HTTP datastore API (`/datastore`), configured with a TOML file.

> **Status:** Early work in progress. Contributions are welcome—see [Contributing](#contributing).

## Features

- **CLI control (`motuman`)**: Send volume, aux send, monitor mute/unmute, initialization, and listing commands from the command line.
- **MIDI bridge (`motu_midi`)**: Listen to a hardware or virtual MIDI controller and map Control Change, Note On, and Note Off messages to MOTU mixer commands, with circular easing and rate throttling.
- **Dual transport**: Sends individual UDP OSC messages when fewer than 10 expanded commands are run, and switches to a single form-encoded HTTP `POST` (`json={...}`) to `http://<ip>/datastore` for batches of 10 or more (for example, `--init`).
- **TOML configuration**: Define the target endpoint, named channels, auxiliary buses, monitor groups, and MIDI mappings in `motu_config.toml`.

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (2021 edition, with `cargo`).
- Platform libraries required by `midir` and `reqwest` (for example, ALSA and OpenSSL development packages on Linux).

## Building and Documentation

Build all binaries:

```sh
cargo build
```

For an optimized build:

```sh
cargo build --release
```

Generate and open the API documentation from Rustdoc comments:

```sh
cargo doc --no-deps --open
```

## Binaries

| Binary | Source | Description |
| --- | --- | --- |
| `motuman` (default) | `src/main.rs` | Command-line interface for sending mixer commands |
| `motu_midi` | `src/bin/motu_midi.rs` | Bridges incoming MIDI messages to MOTU commands |
| `motu_http_get` | `src/bin/motu_http_get.rs` | Experimental helper performing conditional `ETag` GET requests against `http://192.168.1.167/datastore/mix` |
| `motu_http_put` | `src/bin/motu_http_put.rs` | Experimental/incomplete helper posting to `http://192.168.1.167/datastore/mix` (currently sends an empty payload) |
| `read_json_config` | `src/bin/read_json_config.rs` | Helper converting `./pyrefs/oscconfig.json` (not included in this repo) into TOML MIDI mapping sections |

## Usage

### CLI (`motuman`)

```sh
cargo run -- [OPTIONS] [COMMAND]...
```

| Option | Default | Description |
| --- | --- | --- |
| `--config <CONFIG>` | `./motu_config.toml` | Path to the TOML configuration file |
| `--ip <IP[:PORT]>` | `[network].ip_address` | Target MOTU IPv4 endpoint (port defaults to `8000` if omitted) |
| `--port <PORT>` | `8000` | Parsed on the CLI, though `Config::build` currently uses the port from `--ip` or `[network].ip_address` |
| `-m, --monitor <true\|false>` | — | Enable (`true`, unmute) or disable (`false`, mute) all configured monitor groups |
| `-c, --channel <CHANNEL>` | — | Target channel index (used with `--vol` and/or `--aux-channel`) |
| `--vol <VOLUME>` | — | Set fader level for `--channel` |
| `-a, --aux-channel <AUX_CHANNEL>` | — | Target auxiliary bus index for a send (requires `--channel`) |
| `-s, --send-amount <SEND_AMOUNT>` | `0.0` (when sending) | Aux send level (used with `--channel` and `--aux-channel`) |
| `-i, --init` | `false` | Reset all configured channels to volume `1.0`, all channel-to-aux sends to `0.0`, and unmute all monitor groups |
| `-l, --list-channels` | `false` | Print configured channels, aux channels, and monitor groups |
| `-v, --verbose` | `false` | Currently parsed but unused |
| `[COMMAND]...` | — | Compact per-channel commands to set multiple channels in one invocation: `<ch>/v/<vol>` (or `vol`), `<ch>/s/<aux>/<val>` (or `send`), `<ch>/m` (`mute`, `<ch>/m/1`, `<ch>/m/0`), `<ch>/u` (`unmute`) |

Examples:

```sh
# List channels, aux channels, and monitor groups from motu_config.toml
cargo run -- --list-channels

# Set channel 2 fader to 0.75 on a specific MOTU interface
cargo run -- --ip 192.168.1.167:9998 --channel 2 --vol 0.75

# Set channel 2 send to aux channel 4 to 0.5
cargo run -- --channel 2 --aux-channel 4 --send-amount 0.5

# Set multiple channels in a single command (volume, aux send, mute/unmute)
cargo run -- 2/v/1.0 2/s/1/0.5 4/v/0.0 3/m 5/u

# Mute all configured monitor groups
cargo run -- --monitor false

# Reset configured channels, sends, and monitor groups
cargo run -- --init
```

### MIDI Bridge (`motu_midi`)

```sh
cargo run --bin motu_midi
```

`motu_midi` loads `./motu_config.toml` and looks for a MIDI input port whose name contains `midi_config.input` (case-insensitive). If no match is found, it picks the only available port or prompts you to select one interactively.

Incoming CC, Note On, and Note Off messages matching `midi_config.midi_channel` (1-based) and a configured number are scaled with a circular easing curve (`1.0 - sqrt(1.0 - x^2)` for `x = value / 127.0`), throttled based on elapsed time and value change, and dispatched to the MOTU interface. Type `Q` and press Enter to close the connection and exit.

## Configuration (`motu_config.toml`)

See the included [`motu_config.toml`](motu_config.toml) for a full example.

```toml
[network]
ip_address = "127.0.0.1:8000"

[monitor_groups]
0 = "OT"

[aux_channels]
0 = "OT_AB"
4 = "H90"

[channels]
2 = "OT"
4 = "Wavestate"

[midi_config]
input = "Faderfox MX12"
output = "Faderfox MX12"
midi_channel = 1

[midi_mapping_cc]
34 = "vol(2)"
74 = "send(2,4)"
121 = "init"

[midi_mapping_note_on]
100 = "init"
101 = "monitor(off)"
102 = "monitor(on)"

[midi_mapping_note_off]
# 4 = "mute(0)"
```

### MIDI Mapping Command Syntax

Values in `[midi_mapping_cc]`, `[midi_mapping_note_on]`, and `[midi_mapping_note_off]` are parsed by `MotuCommand::from_str`:

| Syntax | Command |
| --- | --- |
| `vol(<ch>)` | `MotuCommand::Volume` for channel `<ch>` (initial value `0.66`) |
| `send(<ch>,<aux>)` | `MotuCommand::Send` from `<ch>` to aux `<aux>` (initial value `0.33`) |
| `send(<ch>,<aux1>,<aux2>,...)` | `MotuCommand::ToggleSend` cycling bitmask combinations across the listed aux buses (up to 6 aux buses; total comma-separated entries `< 8`) |
| `mute(<ch>)` | `MotuCommand::Mute` for channel `<ch>` |
| `unmute(<ch>)` | `MotuCommand::Unmute` for channel `<ch>` |
| `monitor(on)` | `MotuCommand::EnableMonitoring` |
| `monitor(off)` | `MotuCommand::DisableMonitoring` |
| `print` | `MotuCommand::PrintSettings` |
| `init` | `MotuCommand::Init` |

Note that `ToggleSend` is expanded into individual `Send` commands by `Motu::run`; calling `MotuCommand::http_command` directly on `ToggleSend` is not yet implemented (`todo!()`), and `MotuCommand::osc_command` returns `None`.

## Testing and Benchmarks

Run unit tests:

```sh
cargo test
```

`src/args_test.rs` checks CLI argument parsing. The tests in `src/lib.rs` construct a `Motu` client targeting `127.0.0.1:8000` and invoke commands without assertions beyond succeeding without error.

Run the Criterion benchmarks (`benches/midi_command_benchmark.rs`):

```sh
cargo bench
```

## Project Structure

```text
src/
├── lib.rs              # Library root exporting public modules
├── main.rs             # Default CLI binary (motuman)
├── args.rs             # CLI arguments (clap) and IPv4 endpoint types
├── args_test.rs        # Unit tests for argument parsing
├── config.rs           # TOML configuration structs and loader
├── midi.rs             # MIDI module root
├── midi/
│   ├── midicommand.rs  # MIDI message wrapper, easing curve, and throttling
│   └── miditype.rs     # MIDI message type enum (CC, NoteOn, NoteOff, Undefined)
├── motu.rs             # Motu client, OSC/HTTP dispatch, and JSON payload builder
├── motu/
│   ├── channel.rs      # Channel and ChannelType types
│   ├── motucommand.rs  # MotuCommand enum and HTTP/OSC/FromStr conversions
│   └── osc.rs          # Minimal UDP client for rosc packets
└── bin/
    ├── motu_midi.rs
    ├── motu_http_get.rs
    ├── motu_http_put.rs
    └── read_json_config.rs
```

## Contributing

Contributions are welcome, especially improvements that follow standard Rust conventions (including documentation and tests). Please check the repository's open issues to see what needs work, or open an issue to discuss changes before submitting a pull request.

## License

This project is licensed under the GNU General Public License v3.0 — see [`LICENSE`](LICENSE) for details.
