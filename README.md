# Mascota Virtual

Windows desktop-pet app written in Rust. One or more procedurally drawn
pixel-art pets roam above every window on all monitors, walk, sit, sleep and
can be dragged with the mouse. A notification-area (tray) icon controls the app.

## Requirements

- Windows 10/11 x64
- Rust with the `stable-x86_64-pc-windows-gnu` toolchain; MSVC build tools are
  not needed (the GNU toolchain is sufficient).

## Build and run

```sh
cargo run --release
cargo run --release -- --count 3
cargo run --release -- --help
```

Options:

- `--count N` — number of pets to show (1–32, default 1)
- `--help` — print usage and exit

Pets currently use the cat sprite; more species are planned.

## Using the pets

- Grab a pet on its visible pixels and drag it with the mouse. Transparent
  pixels and areas outside pets let clicks pass through to windows below.
- Release the mouse to let the pet fall with gravity onto the work area of the
  monitor under it.
- On their own, pets randomly idle, walk (including across monitors), sit and
  sleep.

## Tray menu

Click the tray icon (right or left button) to open its popup menu:

- **Choose pets…** — opens the pet selector window (placeholder in this
  milestone; it will be implemented with the selector)
- **Exit** — removes the tray icon, closes all pet windows and quits cleanly

The tray icon is re-added automatically if Windows Explorer restarts.

## Platform

Windows only. The release build is currently a normal `cargo build --release`
binary; portable single-exe packaging is planned for a later milestone.
