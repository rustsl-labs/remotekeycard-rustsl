<p align="center">
  <img src="assets/banner.svg" alt="RemoteKeycard: keycards work from your inventory" width="100%">
</p>

<p align="center">
  <a href="https://github.com/rustsl-labs/remotekeycard-rustsl/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/rustsl-labs/remotekeycard-rustsl?style=flat-square&color=E8622C"></a>
  <a href="https://github.com/rustsl-labs/remotekeycard-rustsl/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/rustsl-labs/remotekeycard-rustsl/total?style=flat-square&color=2B2F36"></a>
  <a href="https://github.com/rustsl-labs/remotekeycard-rustsl/actions/workflows/build.yml"><img alt="Build" src="https://img.shields.io/github/actions/workflow/status/rustsl-labs/remotekeycard-rustsl/build.yml?branch=main&style=flat-square&label=build"></a>
  <a href="https://github.com/rustsl-labs/rust-sl"><img alt="rust-sl 1.3.0 or newer" src="https://img.shields.io/badge/rust--sl-1.3.0%2B-2B2F36?style=flat-square"></a>
  <img alt="Made in Brazil" src="https://img.shields.io/badge/made%20in-Brazil%20%F0%9F%87%A7%F0%9F%87%B7-009C3B?style=flat-square&labelColor=FFDF00">
</p>

Got the right keycard in your inventory? The door opens. No more digging for it while SCP-173 is
behind you.

| | Works on |
|:---:|---|
| 🚪 | Doors, gates and checkpoints |
| ⚡ | Generators |
| 🔒 | SCP pedestals and other lockers |
| ☢️ | The warhead panel on the surface |

This is a Rust port of [RemoteKeycard](https://github.com/Unbistrackted/RemoteKeycard) 3.5.0 for
[rust-sl](https://github.com/rustsl-labs/rust-sl) servers.

## 📦 Installing

1. Download the file for your system from the
   [latest release](https://github.com/rustsl-labs/remotekeycard-rustsl/releases/latest):

   | System | File |
   |---|---|
   | Windows | `remotekeycard.dll` |
   | Linux | `libremotekeycard.so` |

2. Put it in `RustSL/plugins/<port>`, or in `RustSL/plugins/global` to use it on every server of the
   computer.
3. Restart the server, or type `plugins reload` in its console.

<details>
<summary>Where is the <code>RustSL</code> folder?</summary>

| System | Folder |
|---|---|
| Windows | `%AppData%\SCP Secret Laboratory\RustSL` |
| Linux | `~/.config/SCP Secret Laboratory/RustSL` |

</details>

## ⚙️ Settings

The first start writes `RustSL/configs/<port>/RemoteKeycard/config.toml`. Change it and type
`plugins reload`.

| Key | Default | What it does |
|---|:---:|---|
| `is_enabled` | `true` | Turns the whole plugin on or off |
| `affect_doors` | `true` | Works on doors, gates and checkpoints |
| `affect_generators` | `true` | Works on generators |
| `affect_scp_lockers` | `true` | Works on SCP pedestals and other lockers |
| `affect_warhead_panel` | `true` | Works on the warhead panel |
| `amnesia_matters` | `true` | Players with amnesia have to hold their card |
| `debug` | `false` | Logs every time somebody has no access with what they hold |

## 🔀 Differences from the original

- **Surface access passes aren't wasted.** One is only used up when it opens a gate, and any other
  card that fits goes first. The original can also take it when the gate is locked or the player
  holds a card that opens it.
- **The Micro H.I.D. pedestal stays shut.** It asks for no permission, so no card opens it.
- **Other plugins have their say.** If one cancels the interaction, no card is used.
- **`show_exceptions` is gone.** rust-sl always logs the errors of plugins.

## 🛠️ Building

You need stable Rust:

```sh
cargo build --release
```

The library is in `target/release`.

## 💛 Credits

The original [RemoteKeycard](https://github.com/Unbistrackted/RemoteKeycard) is by **Beryl** and
**Parkeymon** and maintained by **Unbistrackted**. The Rust port is by
**[TryPr0x](https://trypr0x.lol)**.
