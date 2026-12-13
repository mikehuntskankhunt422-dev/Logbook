# Tonewell

A free photo colour-grading and filter app. It runs entirely on your device: pictures are never uploaded.

## Get the app

### On your PC (Windows)

1. Open the [Tonewell release](https://github.com/mikehuntskankhunt422-dev/Logbook/releases/tag/tonewell-v0.1.0) and download `Tonewell_0.1.0_x64-setup.exe`.
2. Run it. It installs for your user account; no administrator needed.
3. If "Windows protected your PC" appears, click **More info**, then **Run anyway** (the app isn't signed with a paid certificate).

Tonewell then has its own Start-menu entry and window, works offline, saves exports with a normal Save dialog, and shows up under **Open with** when you right-click a picture. Linux packages (`.AppImage`, `.deb`) are on the same page.

### Other ways

- **No install:** double-click `web/index.html`.
- **From a browser:** put the `web` folder on any web host, open it in Chrome or Edge and choose *Install*.

Pictures you open and their edits are kept until you close them, so you can pick up where you left off.

## Building the installer

`.github/workflows/tonewell-desktop.yml` builds it on GitHub whenever `tonewell/` changes and publishes it on the release above. To build it yourself: install [Rust](https://rustup.rs) and Node.js, then in `desktop/` run `npx @tauri-apps/cli@2.12.0 build`. The app's page is `web/`; `desktop/src-tauri/` is the window around it.

## What it does

- **Light, curve, colour, colour mixer, colour grading, effects, detail, geometry:** the full set of colour-grading controls
- **Glow & lens:** glow, halation, soft blur, tilt-shift, chromatic aberration, lens distortion (fisheye)
- **Retro & glitch:** VHS, scanlines, glitch, RGB split, light leaks
- **Artistic:** gradient maps (thermal, night vision, infrared, cyanotype and more), pencil sketch, neon edges, halftone, pixelate, posterize, dither, hue shift, invert, mirror and kaleidoscope
- **Frame:** white, black or instant-print borders
- **Filters:** 60 built-in filters in categories (Aesthetics such as Dreamcore, Weirdcore and Y2K; Film; Cinema; B&W; Art; Retro tech), search, strength from 0 to 200%, **stack** up to 8 filters on top of each other, **Surprise me** for random looks, save your own (including stacks), update, rename, export and import them
- Before/after, histogram, undo/redo, auto, copy/paste settings, several pictures at once with sync, export to JPEG, PNG or WebP at full size

Needs a browser with WebGL 2 (any recent Chrome, Edge, Firefox or Safari).
