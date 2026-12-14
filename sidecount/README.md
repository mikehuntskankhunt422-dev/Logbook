# Sidecount

Count the people on every side of anything: a vote, an election, a debate, a war, a snowball fight. Add as many sides as you like, as many people as you like on each, and watch the totals roll.

## Get the app (Windows 10 or 11)

1. Download `Sidecount_1.0.0_x64-setup.exe` (about 2–3 MB) from the latest run of the **Sidecount installer** workflow (Actions tab → *Sidecount installer* → the newest run → *Artifacts*). It comes zipped; unzip it.
2. Run it. It installs for your user account, no administrator needed, and adds Sidecount to the Start menu.
3. If "Windows protected your PC" appears, click **More info**, then **Run anyway** (the app isn't signed with a paid certificate).

It uses Windows' built-in Edge WebView2, so the app itself stays tiny. Everything is saved on your computer as you go.

**No install:** double-click `web/index.html` to use it in your browser.

## What it does

- **Boards:** as many as you like (tabs along the top), each with its own title and unit (*votes*, *strength*, *troops*, anything). Start from Blank, Yes / No vote, Belligerents or Election.
- **Sides:** unlimited, each with a name, colour and icon (any emoji or flag). Reorder, duplicate, sort, delete.
- **People:** unlimited on each side. Type several at once separated by commas; `Name:5` gives someone a weight of 5. Use − / + (Shift for ±10) or click a number to type it (`1.5k`, `2m` work). Drag someone's avatar onto another side to switch them.
- **Live view:** odometer-rolling numbers everywhere, an animated donut, a tug-of-war bar with the 50% line, ranks and a crown for the leader, confetti and a toast when the lead changes, and a glowing background in the leader's colours.
- **Race view:** a ranked bar race that re-sorts itself as numbers change.
- **Find a person** (Ctrl+F) across all sides, **undo / redo** everything (Ctrl+Z / Ctrl+Y), **export** a board as a file or CSV and **import** it again.

## Building the installer yourself

Install [Rust](https://rustup.rs) and Node.js, then in `desktop/` run `npx @tauri-apps/cli@2.12.0 build --bundles nsis`. The app's page is `web/index.html`; `desktop/src-tauri/` is the window around it.
