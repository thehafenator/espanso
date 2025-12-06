# espanso-ahk: AutoHotkey Syntax for Espanso

Fork of espanso adding AutoHotkey v2-inspired syntax for text expansions.

## Quick Start

Place `.ahk` files in your espanso `match/` directory alongside `.yml` files.

### Syntax Examples
```ahk
; Email shortcuts (word boundaries)
::.e::myemail@gmail.com

; Immediate expansion (no word boundaries)
:*:.sig::Best regards

; Open URL in default browser
:x:.google::Run("https://www.google.com/")

; Execute shell command
:x:.edit::Shell("code /path/to/file")

; Comments
; Lines starting with ; are ignored
```

## Installation

### Build from source
```bash
git clone https://github.com/thehafenator/espanso.git
cd espanso
cargo build --release --features wayland
```

### Configuration
Create config structure:
```
~/.config/espanso/
├── config/default.yml    # espanso settings
└── match/
    └── base.ahk          # your expansions
```

Example `config/default.yml`:
```yaml
keyboard_layout: { layout: us }
backend: clipboard
restore_clipboard_delay: 1000
```

### Run
```bash
ESPANSO_CONFIG_DIR=~/.config/espanso ./target/release/espanso start --unmanaged
```

## Syntax Reference

| Syntax | Description | Example |
|--------|-------------|---------|
| `::trigger::text` | Word boundary trigger | `::.e::email@example.com` |
| `:*:trigger::text` | Immediate trigger | `:*:.sig::Regards` |
| `:x:trigger::Run("url")` | Open URL | `:x:.g::Run("https://google.com")` |
| `:x:trigger::Shell("cmd")` | Shell command | `:x:.ls::Shell("ls -la")` |
| `; comment` | Comment line | `; This is ignored` |

## Implementation Details

- **Parser**: `espanso-config/src/matches/group/loader/ahk/parse.rs`
- **Importer**: `espanso-config/src/matches/group/loader/ahk/mod.rs`
- **Registration**: `espanso-config/src/matches/group/loader/mod.rs`
- **File Discovery**: `espanso-config/src/config/resolve.rs` (added `*.ahk` to `STANDARD_INCLUDES`)

AHK files are parsed directly into espanso's internal `Match` format. Both YAML and AHK files can coexist in the same configuration.

## Why AHK Syntax?

- **Less verbose**: `::e::email` vs YAML's multi-line structure
- **Familiar**: AutoHotkey users already know the syntax
- **Scannable**: Easy to see all triggers at a glance
- **Error-resistant**: No indentation sensitivity

## License

GPL-3.0 (same as espanso)
