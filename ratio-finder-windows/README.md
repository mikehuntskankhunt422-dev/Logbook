# Ratio Finder for Windows

A desktop build of the Ratio finder page: type in numbers and see their simplified ratio, with odometer figures and pie, bar, column, stacked and waffle charts.

## Build

From `source/` on Linux (no Wine needed):

```bash
npm ci
npx electron-builder --win dir --x64
node ico.js
NSISDIR=~/.cache/electron-builder/nsis/nsis-3.0.4.1 ~/.cache/electron-builder/nsis/nsis-3.0.4.1/linux/makensis installer.nsi
```

`ico.js` makes `build/icon.ico` and puts the icon and version info into the exe (it needs Playwright).
The installer is written to `dist/Ratio-Finder-Setup-1.0.0.exe`. It installs per user to `%LOCALAPPDATA%\Programs\Ratio Finder`.
