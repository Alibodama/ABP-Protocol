# macOS client

Status: command-line client only. A Network Extension / NEPacketTunnelProvider
app is not implemented, and this repository does not request Apple entitlements.

The macOS CI job builds `abp-client`, `abp-forward`, and `abp-socks`. Those
binaries are the supported macOS client for 0.1.0-alpha.2. They are not a
system VPN. Signing, notarization, and an App Store build are not provided.
