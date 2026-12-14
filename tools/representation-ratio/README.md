# Representation Ratio

A small Windows desktop app (Electron) that compares two values and says how many
times something is over- or underrepresented.

- Ratio = value 1 ÷ value 2.
- A ratio above 1 means overrepresented that many times; below 1, flip it (1 ÷ ratio)
  for how many times underrepresented.

## Build the Windows app

```bash
npm install
npm run build:win
```

The app lands in `out/Representation Ratio-win32-x64/`. Zip that folder to share it.
`seticon.mjs` sets the .exe icon and version info without needing Windows or Wine.
