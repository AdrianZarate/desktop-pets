# Mascota Virtual

Windows desktop-pet app written in Rust. One or more procedurally drawn
pixel-art pets roam above every window on all monitors, walk, sit, sleep and
can be dragged with the mouse. A native pet selector chooses how many pets of
each species to show, and a notification-area (tray) icon controls the app.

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

- no arguments — restores the saved selection and opens the pet selector
- `--count N` — number of pets to show (1–32); uses a fixed count, does not
  open the selector and does not overwrite the saved selection
- `--selector` — open only the pet selector window (advanced/internal; the
  app normally launches it on startup or from the tray)
- `--help` — print usage and exit

Pets currently use the cat sprite; distinct species art is planned. The
selector already tracks separate counts for Cat, Dog, Cow, Horse and Chicken.

## Pet selector

The selector opens on startup when the app is launched without CLI arguments,
and from the tray menu's **Choose pets…** item. It is a separate window titled
"Mascota virtual — Choose your pets" showing one card per species (Cat, Dog,
Cow, Horse, Chicken) with an animated pixel-art preview, the species name and
a `−` / count / `+` control. Each species can have 0–10 pets and the total is
capped at 32.

Click **Release pets** to apply the selection: the running app adds or removes
pet windows so the pets on screen match the counts exactly. Closing the
selector leaves the pets running; the app stays in the tray. Only one copy of
the app runs at a time; launching it again while a copy is running asks that
copy to open the selector.

The selection is saved to `%APPDATA%\mascota-virtual\config.json` whenever it
is applied (created atomically via a temporary file). A missing or corrupt
config falls back to one Cat. For tests or smoke runs, the
`MASCOTA_VIRTUAL_CONFIG_DIR` environment variable overrides the config
directory.

## Using the pets

- Grab a pet on its visible pixels and drag it with the mouse. Transparent
  pixels and areas outside pets let clicks pass through to windows below.
- Release the mouse to let the pet fall with gravity onto the work area of the
  monitor under it.
- On their own, pets randomly idle, walk (including across monitors), sit and
  sleep.

## Tray menu

Click the tray icon (right or left button) to open its popup menu:

- **Choose pets…** — opens the pet selector window
- **Exit** — removes the tray icon, closes all pet windows and quits cleanly

The tray icon is re-added automatically if Windows Explorer restarts.

## Platform

Windows only. The release build is currently a normal `cargo build --release`
binary; portable single-exe packaging is planned for a later milestone.
