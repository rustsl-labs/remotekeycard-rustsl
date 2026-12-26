# RemoteKeycard for rust-sl

Keycards work from the inventory, without holding them.

This is a port of [RemoteKeycard](https://github.com/Unbistrackted/RemoteKeycard) 3.5.0 to Rust, for
servers that run [rust-sl](https://github.com/rustsl-labs/rust-sl) 1.3.0 or newer. The original is
by Beryl and Parkeymon and maintained by Unbistrackted.

## Installing

Download the library from the
[latest release](https://github.com/rustsl-labs/remotekeycard-rustsl/releases/latest):
`remotekeycard.dll` for Windows, `libremotekeycard.so` for Linux. Put it in `RustSL/plugins/<port>`,
or in `RustSL/plugins/global` for every server of the computer. Then restart the server or run
`plugins reload`.

The `RustSL` folder is in `%AppData%\SCP Secret Laboratory` on Windows and in
`~/.config/SCP Secret Laboratory` on Linux.

## Settings

The first start writes `RustSL/configs/<port>/RemoteKeycard/config.toml`:

| Key | Default | Effect |
|---|---|---|
| `is_enabled` | `true` | whether the plugin does anything |
| `debug` | `false` | logs every time somebody has no access with what they hold |
| `amnesia_matters` | `true` | amnesia keeps the cards in the inventory from working |
| `affect_doors` | `true` | works on doors, gates and checkpoints |
| `affect_generators` | `true` | works on generators |
| `affect_scp_lockers` | `true` | works on SCP pedestals and other lockers |
| `affect_warhead_panel` | `true` | works on the panel of the warhead on the surface |

`plugins reload` reads it again.

## Differences from the original

- A surface access pass in the inventory is only used up when it opens a gate. The original can
  also take it when the gate is locked or the player holds a card that opens it.
- Other cards go before a surface access pass.
- Keycards don't open the Micro H.I.D. pedestal, which asks for no permission.
- If another plugin cancels the interaction, no card is used.
- `show_exceptions` is gone. rust-sl always logs the errors of plugins.

## Building

```sh
cargo build --release
```

The library is in `target/release`.
