# Blues Harmonica Tuner TUI

A terminal app that listens to your microphone while you play a diatonic harmonica and shows,
hole by hole, which note you're hitting and how far off pitch it is. Use it to check whether
your blows, draws and bends are accurate.

Built with [ratatui](https://ratatui.rs).

## Planned features

- Live microphone input (`cpal`)
- Real-time pitch detection (`pitch-detection`, McLeod / YIN)
- A 10-hole harmonica layout with blow and draw rows, where the hole being played lights up
- Cents deviation meter (flat / in tune / sharp)
- Bend detection (e.g. 3-draw ♭3)
- Selectable harmonica key (C, G, A, …)

## Build & run

```sh
# Linux needs ALSA headers: sudo apt install libasound2-dev
cargo run --release
```

## License

MIT
