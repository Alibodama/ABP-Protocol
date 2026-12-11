# پروتکل ABP

**ALIBODAMA Protocol (ABP)** پروژهٔ متن‌باز برای توسعهٔ یک پروتکل شبکهٔ مستقل است. نسخهٔ فعلی آزمایشی است: 0.1.0-alpha.1.

## قابلیت‌های واقعی نسخهٔ فعلی

- هستهٔ Rust برای فریم‌های ABP با هدر ۱۶ بایتی و اعتبارسنجی سخت‌گیرانه.
- سرور TCP، کلاینت خط فرمان، فورواردکنندهٔ محلی TCP و پروکسی محلی SOCKS5.
- انتقال رمزگذاری‌شده با TLS 1.3 و بررسی زنجیرهٔ گواهی و نام سرور.
- احراز هویت با توکن تصادفی حداقل ۳۲ بایتی درون کانال TLS.
- ارسال و دریافت فریم‌های Data، Ping/Pong، Open/OpenOk و Close.
- انتقال TCP به مقصدهایی که مدیر سرور IP:Port آن‌ها را صریحاً مجاز کرده است.
- SOCKS5 با پشتیبانی از CONNECT بدون رمز محلی؛ مقصدهای دامنه‌ای در سمت کلاینت resolve می‌شوند و IP نهایی همچنان باید در allowlist سرور باشد.
- محدودیت ۱۲۸ اتصال هم‌زمان و حداکثر ۱ مگابایت برای payload هر فریم.
- تست ارتباط واقعی کلاینت و سرور و فوروارد TCP در CI.

## راه‌اندازی SOCKS5

ابتدا در سرور مقصدهای مجاز را تنظیم کنید:

```bash
export ABP_SERVER_TOKEN="$(openssl rand -hex 32)"
export ABP_ALLOWED_TARGETS="203.0.113.25:443,198.51.100.10:80"
cargo run --release -p abp-node --bin abp-server -- \
  --listen 0.0.0.0:8443 --cert server.crt.pem --key server.key.pem
```

در دستگاه کلاینت همان توکن را قرار دهید:

```bash
export ABP_TOKEN="همان-توکن-تصادفی-سرور"
cargo run --release -p abp-node --bin abp-socks -- \
  --local 127.0.0.1:1080 --addr vpn.example.com:8443 \
  --server-name vpn.example.com --ca trusted-ca.pem
```

در برنامهٔ موردنظر، پروکسی را روی SOCKS5 با آدرس 127.0.0.1 و پورت 1080 تنظیم کنید. فقط فرمان CONNECT پشتیبانی می‌شود؛ BIND و UDP ASSOCIATE پشتیبانی نمی‌شوند. SOCKS5 محلی رمز عبور ندارد، پس آن را فقط روی loopback اجرا کنید. DNS در دستگاه کلاینت resolve می‌شود و از تونل ABP عبور نمی‌کند. سرور IP:Port نهایی را با allowlist خود کنترل می‌کند.

## محدودیت‌های مهم

- این قابلیت پروکسی TCP است، نه VPN سراسری یا تونل IP.
- هنوز TUN/TAP، مسیریابی بسته‌ها، DNS از داخل تونل و UDP وجود ندارد.
- مدیریت کاربران، چرخش و لغو توکن و پنل مدیریت هنوز وجود ندارد.
- برنامهٔ Android VPNService، رابط گرافیکی Windows، کلاینت TUN لینوکس و macOS هنوز پیاده‌سازی نشده‌اند؛ باینری خط فرمان Rust برای Windows و macOS ساخته می‌شود.
- ماژول جداگانهٔ abp-crypto هنوز به انتقال TCP متصل نشده است.
- پروژه ممیزی امنیتی مستقل نشده و برای ترافیک حساس یا استفادهٔ تولیدی مناسب نیست.

## ساخت و تست

با نصب Rust stable به همراه rustfmt و clippy:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --bins --release
```

متن مجوز Apache-2.0 در فایل LICENSE قرار دارد.
