# lowtide
An audio-visualizer for the command-line.

Looks and feels a lot like [cava](https://github.com/karlstav/cava),
but in Rust :)

## Features
- Themes, including gradients.
- Configurable sample size, FFT size, low and high cut-off frequencies,
  noise reduction threshold and FPS.
- The above, also configurable via a config file.
- ...more to come in the future!

## Build and Install

> [!NOTE]
> Depdendencies:
> - [Pipewire](https://www.pipewire.org/) (build + runtime)
> - [Rust](https://rust-lang.org/tools/install) (1.100.x or up) (build)
> - A `C` compiler (build)

### From [crates.io](https://crates.io/crates/lowtide)

```bash
cargo install lowtide
```

### From `main`

```
cargo install --git https://github.com/spaceavenue/lowtide.git --bin lowtide
```

### Build

```bash
git clone https://github.com/spaceavenue/lowtide.git
cd lowtide

cargo build --release
```

## Usage
```bash
# Set custom noise reduction and foreground color.
lowtide --noise-reduction 80 --fg '#b00b69'

# See all options with descriptions
lowtide --help
```

### Config file

The config is loaded from:
  - `$XDG_CONFIG_HOME/lowtide/config.toml`
  - `$HOME/.config/lowtide/config.toml`, if `XDG_CONFIG_HOME` is unset

If neither is found, `lowtide` loads with the default config
(and any CLI options you provided).

Specify a custom location with `lowtide --config <path>`. If this file isn't
found, it exits with an error.

See the [example config](./docs/config.toml) for all current options and format
specifics.
> Note that as new options are added, this file may lag behind because I'm
> forgetful. Sorgy.

The config is only a subset of TOML. The following returns an error:
- Keys with special chars other than `-` and `_`. This includes whitespace, so `"some key"` doesn't work.
- Multi-line strings/literals/arrays.
- Floating point values.
- Strings with escaped values other than: `\\, \", \n, \r, \t`.
- Inline tables (like `these = { some = "hey guys", final = "jarona" }`).
- Table arrays like `[[sorrytokeepyouwaiting]]`

The order of precedence is: defaults -> config file -> CLI options.

## License

This project is licensed under the [MIT License](./LICENSE).
