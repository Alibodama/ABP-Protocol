# systemd service template

This template runs one ABP server instance under a dedicated unprivileged `abp` user. It assumes the binary is installed at `/usr/local/bin/abp-server` and that the certificate/key are readable by the service account.

1. Create a service user and configuration directory:

```bash
sudo useradd --system --home /nonexistent --shell /usr/sbin/nologin abp
sudo install -d -o root -g abp -m 0750 /etc/abp
```

2. Create `/etc/abp/default.env` with actual values (do not commit this file):

```ini
ABP_LISTEN=0.0.0.0:8443
ABP_CERT=/etc/abp/server.crt.pem
ABP_KEY=/etc/abp/server.key.pem
ABP_SERVER_TOKENS=REPLACE_WITH_TOKEN_ONE,REPLACE_WITH_TOKEN_TWO
ABP_ALLOWED_TARGETS=203.0.113.25:443,198.51.100.10:80
```

Generate each token with `openssl rand -hex 32`; `ABP_SERVER_TOKENS` accepts 1–256 comma-separated tokens, each 32–512 bytes. All active tokens share the same destination allowlist. For compatibility, a single `ABP_SERVER_TOKEN` is still accepted. Restrict the env file to root ownership and group-readable only if the service needs it:

```bash
sudo chown root:abp /etc/abp/default.env
sudo chmod 0640 /etc/abp/default.env
```

Set certificate and key file permissions so the `abp` group can read them without granting access to other users. Do not use the documentation IP addresses above as real destinations; replace them with the exact target services you administer.

3. Install the service template and enable an instance:

```bash
sudo install -m 0644 systemd/abp-server@.service /etc/systemd/system/abp-server@.service
sudo systemctl daemon-reload
sudo systemctl enable --now abp-server@default
sudo systemctl status abp-server@default
```

This template has not been validated against every Linux distribution's systemd version. Review the sandboxing settings and certificate permissions on the target host before deployment. ABP remains experimental and is not a production VPN.
