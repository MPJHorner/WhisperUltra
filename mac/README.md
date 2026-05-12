# macOS bundling

Three shell scripts assemble `WhisperUltra.app` on top of the bare Rust
release binary:

| Script                      | Output                                                        |
|-----------------------------|---------------------------------------------------------------|
| `build-app.sh [<triple>]`   | `target/<triple>/release/WhisperUltra.app`                    |
| `build-app-universal.sh`    | `target/universal-apple-darwin/release/WhisperUltra.app` (+ .dmg) |
| `build-dmg.sh [<triple>]`   | `target/<triple>/release/WhisperUltra-<ver>-<triple>.dmg`      |

All three are idempotent; rerun them after editing `mac/Info.plist` or
the icon. They expect `icon/AppIcon.icns` to already exist — run
`make icon` first.

## Code signing

`build-app.sh` and `build-app-universal.sh` look for `APPLE_CERT_ID` in
the environment. With it set (`"Developer ID Application: …"`) they run
`codesign --options runtime --timestamp` against both the inner binary
and the bundle. Without it the bundle ships unsigned — users have to
right-click → Open the first time, and there's no notarisation.

For real distribution we'd also notarise with `xcrun notarytool` and
staple the ticket onto the .dmg. The release workflow leaves a hole
for that step (`Notarize` is a TODO once we have a paid Apple Dev
account).
