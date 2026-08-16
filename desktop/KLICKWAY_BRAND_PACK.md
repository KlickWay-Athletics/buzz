# KlickWay Hive brand pack

KlickWay-specific presentation is intentionally kept as a thin layer over
upstream Buzz so security and product updates can be merged without repeatedly
reworking the application.

## Product identity

- Display name: `KlickWay Hive`
- macOS bundle identifier: remains `xyz.block.buzz.app`
- Keychain service: remains `buzz-desktop`
- Deep-link scheme: remains `buzz://`

The technical identifiers stay unchanged so existing owner identities,
community links, and saved credentials remain compatible.

## Theme pair

The existing first-party `buzz` / `buzz-dark` pair is presented to users as
`KlickWay` and `KlickWay Dark`. Follow-system switching continues to work.

Approved primary colors are red `#E4111D` and black `#010101`. Approved
secondary colors are blue `#004F98` and orange `#E8922D`. The theme's
light/dark gradients live in four variables near the top of
`src/shared/styles/globals/theme.css`:

- `--klickway-gradient-light-top`
- `--klickway-gradient-light-bottom`
- `--klickway-gradient-dark-top`
- `--klickway-gradient-dark-bottom`

## Artwork

The approved SharePoint secondary-logo SVGs are stored in `src/assets/brand`.
They are used for the light and dark loading states. Future app-icon work should
derive from the same approved artwork.

The source references are in Get Shit Done → 07_Marketing → Marketing Material
→ logo-alt, with the palette reference at Marketing Material/brandcolors.png.
