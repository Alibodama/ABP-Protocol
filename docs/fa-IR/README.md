# پروتکل ABP

**ALIBODAMA Protocol (ABP)** پروژهٔ متن‌باز برای توسعهٔ یک پروتکل شبکهٔ مستقل است. نسخهٔ فعلی آزمایشی است: 0.1.0-alpha.1.

## قابلیت‌های واقعی نسخهٔ فعلی

- هستهٔ Rust برای فریم‌های ABP با هدر ۱۶ بایتی و اعتبارسنجی سخت‌گیرانه.
- سرور TCP و کلاینت خط فرمان.
- انتقال رمزگذاری‌شده با TLS 1.3 و بررسی گواهی و نام سرور.
- احراز هویت با توکن تصادفی حداقل ۳۲ بایتی درون کانال TLS.
- ارسال و دریافت فریم Data، پیام Ping/Pong و پایان ارتباط با Close.
- محدودیت ۱۲۸ اتصال هم‌زمان و حداکثر ۱ مگابایت برای payload هر فریم.
- تست ارتباط واقعی کلاینت و سرور با TLS در CI.

سرور فعلی پیام Data را به همان کلاینت برمی‌گرداند. این یک اثبات ارتباط امن و واقعی است، اما هنوز VPN، تونل IP، پروکسی اینترنت، TUN/TAP یا مسیریابی بسته‌ها نیست.

## ساخت و تست

با نصب Rust stable به همراه rustfmt و clippy:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --bins --release
```

## اجرای محلی

ابتدا گواهی آزمایشی بسازید:

```bash
openssl req -x509 -newkey rsa:3072 -nodes \
  -keyout server.key.pem -out server.crt.pem -days 90 \
  -subj "/CN=localhost" \
  -addext "subjectAltName=DNS:localhost,IP:127.0.0.1"
```

در ترمینال سرور یک توکن تصادفی بسازید و سرور را اجرا کنید:

```bash
export ABP_SERVER_TOKEN="$(openssl rand -hex 32)"
cargo run --release -p abp-node --bin abp-server -- \
  --listen 127.0.0.1:8443 --cert server.crt.pem --key server.key.pem
```

در ترمینال دوم همان مقدار را برای کلاینت قرار دهید:

```bash
export ABP_TOKEN="همان-توکن-تصادفی-سرور"
cargo run --release -p abp-node --bin abp-client -- \
  --addr 127.0.0.1:8443 --server-name localhost \
  --ca server.crt.pem --message "سلام از ABP"
```

کلاینت پیام برگشتی را چاپ می‌کند. توکن و کلید خصوصی را در GitHub منتشر نکنید و بررسی گواهی TLS را غیرفعال نکنید.

## محدودیت‌های مهم

- فعلاً فقط TCP پیاده‌سازی شده است.
- قابلیت Data فقط echo است و بسته‌های اینترنت را هدایت نمی‌کند.
- مدیریت کاربران، چرخش و لغو توکن و پنل مدیریت هنوز وجود ندارد.
- برنامهٔ Android، رابط گرافیکی Windows، کلاینت TUN لینوکس و macOS هنوز پیاده‌سازی نشده‌اند.
- ماژول جداگانهٔ abp-crypto هنوز به انتقال TCP متصل نشده است.
- پروژه ممیزی امنیتی مستقل نشده و برای ترافیک حساس یا استفادهٔ تولیدی مناسب نیست.

جزئیات را در مستندات امنیت و نقشهٔ راه مطالعه کنید.
