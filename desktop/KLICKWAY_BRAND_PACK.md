# KlickWay Hive brand pack

KlickWay-specific presentation is intentionally kept as a thin layer over
upstream Buzz so security and product updates can be merged without repeatedly
reworking the application.

## Product identity

- Display name: `KlickWay Hive`
- macOS bundle identifier: remains `xyz.block.buzz.app`
- Keychain service: `klickway-hive`
- Deep-link scheme: remains `buzz://`

Community links and saved application data remain compatible. The Keychain
service is deliberately separate from upstream Buzz so each signed application
owns a stable credential ACL.

## macOS signing and Keychain compatibility

KlickWay Hive must never be installed from an ad-hoc-signed (`codesign -s -`)
application bundle. macOS records the requesting application's designated code
requirement in a Keychain item's access-control list. Reusing the upstream
`buzz-desktop` service therefore creates a password loop when the requesting
application has a different signing identity. Hive uses `klickway-hive` instead.

Release builds must be signed with a persistent KlickWay Apple signing identity;
the current development identity is `Apple Development: SEAN KNOX (7KXYS45FMK)`
under team `8W37BZ2GC8`. Public distribution builds should use a Developer ID
Application identity and be notarized. Never use **Allow all applications to
access this item** as a workaround; that would expose the owner private key to
unrelated local applications.

### One-time identity move from Buzz

1. Keep the original `buzz-desktop` Keychain item and `/Applications/Buzz.app`
   in place as rollback copies.
2. In the original Buzz app, reveal the private key or create an encrypted
   identity backup. Do not send the key through chat, logs, or a shared file.
3. Open the correctly signed KlickWay Hive build and choose the existing
   identity import/restore flow. Paste the `nsec1` key locally, or open the
   encrypted backup and enter its password.
4. Confirm the expected owner public identity before using Hive.
5. Quit and reopen Hive to verify that `klickway-hive` can be read without a
   Keychain prompt. Do not delete the legacy item during this procedure.

This is intentionally user-controlled. Hive does not automatically read,
copy, log, or delete the legacy Buzz secret.

Before installing or launching an upgrade, verify all of the following:

```sh
security find-identity -v -p codesigning
codesign --verify --deep --strict --verbose=2 "/Applications/KlickWay Hive Signed.app"
codesign -d -r- "/Applications/KlickWay Hive Signed.app"
```

The final command must report a certificate-based designated requirement, not
only `cdhash H"..."`. Do not manually add Hive to the legacy `buzz-desktop`
item's Access Control list. The first successful import creates the dedicated
`klickway-hive` item for the signed app.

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
