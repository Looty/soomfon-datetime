# soomfon-datetime in Rust

The date and time plugin as one small program: no Node and no PowerShell. It looks and behaves like the original in the folder above, Hebrew included, and uses the same settings and the same plugin id, so install only one of the two in the same app.

## Build and install
Needs Rust on Windows and the `soomfon-rust` repository in a folder next to this one.

```powershell
.\build.ps1
deckd.exe --install-plugins (Resolve-Path .\com.soomfondatetime.sdPlugin)
```

`deckd.exe` is the `soomfon-rust` app. The folder uses the vendor's plugin format, but it has not been tried in the vendor app yet.

## Differences from the original
- In English, the tails of letters like y, g and p are no longer cut off. The weekday sits slightly lower for that.

## Test
`cargo test`. `cargo run --example preview` draws sample keys for a look.
