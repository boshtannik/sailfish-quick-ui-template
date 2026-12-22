# Quick UI

A tiny swipe-first UI framework and template for Sailfish OS and PC.

Quick UI is built for fast, one-finger, menu-style interfaces: a monochrome
GTA V-like look, a line-based declarative UI language with no curly braces,
compile-time validated UI definitions, generated typed Rust bindings, procedural
sounds, and Sailfish vibration support.

## Plug and go

A `.qui` screen looks like this:

```text
menu main
  title title "My Menu"
  toggle sound "Sound" value=true
  slider volume "Volume" min=0 max=100 step=10 value=80
  action quit "Quit"
```

Edit `ui/screens/main.qui`, include extra menus/fragments, then wire typed
callbacks in `src/main.rs`. Theme colors are exposed as `theme-background`,
`theme-foreground`, `theme-selected-background`, and
`theme-selected-foreground`.

```sh
git clone https://github.com/boshtannik/sailfish-quick-ui-template.git
cd sailfish-quick-ui-template

./do dev        # run on PC
./do check      # backend + compiler tests and workspace checks
./do rpm build  # build the aarch64 RPM
./do rpm deploy --sshlogin user@host --sshpass 'password'  # run on phone
```

No Sailfish SDK is required. `./do rpm deploy` copies the RPM to the phone and
installs it explicitly with `devel-su`; no questions are asked when
`--sshlogin` and `--sshpass` are given.

## Why Quick UI?

- **One-finger control** — swipe up/down to select, right to open/activate,
  left to go back/cancel. Hold and drag, or reverse direction without lifting,
  to jump through several items quickly.
- **Simple UI language** — write menus in `.qui` files using plain lines;
  split reusable menus and fragments into standalone files with `include`.
- **Compiler-checked** — the build-time compiler validates declarations and
  generates typed Rust enums/structs, so invalid UI structure or logic fails at
  compile time.
- **Own components** — monochrome menu rows, right-aligned titles, inverted
  selection, sliders, toggles, single/multi choice pickers, and single-line,
  multi-line and numeric inputs with `underlined`, `bordered` or `none` styles
  and `max-length` limits.
- **Built-in feedback** — generated WAV sounds (select / good action / bad action
  / error) and configurable Sailfish vibration with weak/normal/strong strength.
- **GPU rendering, no Sailfish SDK** — SDL2 + FemtoVG on Sailfish and PC; the
  aarch64 RPM builds with the normal Rust toolchain plus `rpmbuild`.

## Requirements

- Rust stable toolchain; SDL2 dev libraries for PC development.
- **Preview note:** the current GPU backend still uses a sibling Slint 1.20
  checkout at `../slint-sailfish/slint` as the rendering/input substrate. Moving
  to Quick UI's own renderer is the next milestone tracked in `TODO.md`.
- RPM builds: `aarch64-linux-gnu-gcc` and `rpmbuild`. The required libSDL2 link
  sysroot is vendored under `sysroot/`.

## Layout

- `ui/screens/main.qui` — entry screen.
- `ui/menus/` — reusable standalone menus (`about.qui`, `playground.qui`).
- `ui/screens/parts/` — reusable item fragments.
- `ui/lib/quick_ui.slint` — monochrome component library.
- `assets/icons/` — Sailfish launcher icon (SVG source + 86/108/128/172 PNGs).
- `crates/quick-ui-compiler` — `.qui` parser, validator, Slint/Rust generator.
- `crates/quick-ui-backend` — SDL2/OpenGL/FemtoVG, Sailfish Maliit, audio and
  vibration.
- `src/main.rs` — app wiring, callbacks, themes and configuration.
- `TODO.md`, `PLAN.md`, `LOG.md` — development tracker and design history.
