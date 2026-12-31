# GridCraft app icon

One of the icons of the Lanto office suite, drawn by titcsoft for this fork: a rounded tile in
Lanto green `#00653e`, and on it a 3 × 3 grid of cells in three shades, white, `#9fe0c0` and `#45b585`, whose first cell is the orange dot `#f0a030`.
Lanto shows the same drawing beside the files this app opens
(`apps/web/src/components/office-file-icon.tsx` there): change one, change both.

It replaces upstream's icon. It is original geometry, not modelled on any vendor's logo.

## Geometry

A 512 × 512 viewBox and a rounded square (`rx=120`). At 24 px and less the drawing is
`gridcraft-small.svg`, which has four cells instead of nine. Windows and Linux use the full tile. The macOS
icons (`.icns`, `gridcraft-macos-512.png`) sit on Apple's grid: an 824/1024 body with a transparent
margin.

## Files

| File | Use |
|---|---|
| `gridcraft.svg` | Canonical artwork; also `hicolor/scalable` |
| `gridcraft-small.svg` | The drawing for 24 px and less |
| `gridcraft-1024.png` | 1024 px render of the full tile |
| `gridcraft-macos-512.png` | Runtime Dock icon on macOS (embedded by the app) |
| `gridcraft.icns` | macOS bundle icon (`CFBundleIconFile`) |
| `gridcraft.ico` | Windows exe icon, 16–256 px (embedded by `apps/gridcraft/build.rs`), and the favicon of the editor in Lanto |
| `hicolor/<size>/apps/ai.storyteller.gridcraft.png` | Linux icon theme, 16–512 px; the 256 px one is also the runtime window icon on Windows and Linux |
| `hicolor/scalable/apps/ai.storyteller.gridcraft.svg` | Linux scalable icon |

The app ID is `ai.storyteller.gridcraft`.

## Regenerate

Edit both `.svg` masters, then run `packaging/icons.sh`. It needs `resvg`, and `iconutil` for the
`.icns` (macOS only). It packs the `.ico` with `cargo xtask ico`.

## Nightly channel

This fork ships no Nightly. The Nightly files are still upstream's and show upstream's earlier
artwork, so `packaging/nightly-icons.py --check` fails here and `packaging/icons.sh` leaves them
alone. What follows is upstream's description of them.

The nightly (`nightly-v1`) derivatives keep the artwork, geometry and the Mac padding unchanged and
change only the field colour: `#1f9d55` in the stable icon, `#14532d` in
`gridcraft-nightly.svg`. There is no letter, badge or crescent; the app and the Launcher name the
channel in text (`GridCraft Nightly`, the `ai.storyteller.gridcraft.nightly-v1` window id).

`gridcraft-nightly.svg` is the vector master. `packaging/nightly-icons.py` renders every frame from
it at its own size (never an upscale) and packs the nine-frame ICO and the eleven-slot ICNS; it
uses `resvg` when present, else a headless Chrome. Each output's SHA-256, the palette and the
method are recorded in [`nightly-provenance.json`](nightly-provenance.json), and
`python3 packaging/nightly-icons.py --check` verifies the committed files still match it.
