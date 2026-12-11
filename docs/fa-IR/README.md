# پروتکل ABP

**ALIBODAMA Protocol (ABP)** پروژهٔ متن‌باز برای توسعهٔ یک پروتکل شبکهٔ مستقل است. نسخهٔ فعلی آزمایشی است: 0.1.0-alpha.1.

## قابلیت‌های واقعی نسخهٔ فعلی

- هستهٔ Rust برای فریم‌های ABP با هدر ۱۶ بایتی و اعتبارسنجی سخت‌گیرانه.
- سرور TCP، کلاینت خط فرمان و فورواردکنندهٔ محلی TCP.
- انتقال رمزگذاری‌شده با TLS 1.3 و بررسی گواهی و نام سرور.
- احراز هویت با توکن تصادفی حداقل ۳۲ بایتی درون کانال TLS.
- ارسال و دریافت فریم‌های Data، Ping/Pong، Open/OpenOk و Close.
- انتقال بایت‌های TCP به یک مقصد مشخص که مدیر سرور آن IP:Port را صریحاً مجاز کرده است.
- محدودیت ۱۲۸ اتصال هم‌زمان و حداکثر ۱ مگابایت برای payload هر فریم.
- تست ارتباط واقعی کلاینت و سرور و فوروارد TCP در CI.

## راه‌اندازی فوروارد TCP

مدیر سرور باید مقصد را به‌صورت IP:Port مجاز کند. مقدار نمونه را با IP و پورت واقعی سرویس خود جایگزین کنید:

```bash
export ABP_SERVER_TOKEN="$(openssl rand -hex 32)"
export ABP_ALLOWED_TARGETS="TARGET_IP:PORT"
cargo run --release -p abp-node --bin abp-server -- \
  --listen 0.0.0.0:8443 --cert server.crt.pem --key server.key.pem
```

در دستگاه کلاینت، همان توکن را قرار دهید و فورواردکننده را اجرا کنید:

```bash
export ABP_TOKEN="همان-توکن-تصادفی-سرور"
cargo run --release -p abp-node --bin abp-forward -- \
  --local 127.0.0.1:18080 --addr vpn.example.com:8443 \
  --server-name vpn.example.com --ca trusted-ca.pem \
  --remote TARGET_IP:PORT
```

برنامه‌های محلی با اتصال به 127.0.0.1:18080 از مسیر ABP به مقصد مجاز متصل می‌شوند. مقصد باید دقیقاً در ABP_ALLOWED_TARGETS سرور وجود داشته باشد. فقط IP عددی و پورت پذیرفته می‌شود؛ نام دامنه در این نسخه مجاز نیست.

## محدودیت‌های مهم

- این قابلیت یک TCP port-forward ثابت است، نه VPN سراسری، SOCKS Proxy یا تونل IP.
- هنوز TUN/TAP، مسیریابی بسته‌ها، DNS proxy و UDP وجود ندارد.
- مدیریت کاربران، چرخش و لغو توکن و پنل مدیریت هنوز وجود ندارد.
- برنامهٔ Android، رابط گرافیکی Windows، کلاینت TUN لینوکس و macOS هنوز پیاده‌سازی نشده‌اند.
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
