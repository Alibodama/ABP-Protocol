# Windows client

Status: command-line client only. No windowed application and no Wintun VPN
driver are implemented.

The same binaries built by the Windows CI job are the Windows client:

- `abp-client.exe`
- `abp-forward.exe`
- `abp-socks.exe`

They speak the same ABP/1 TLS 1.3 protocol as the Linux server. Local listeners
must stay on `127.0.0.1` or `::1`. A graphical Windows 10/11 interface is planned
and is not part of 0.1.0-alpha.2.
