# پروتکل شبکهٔ ALIBODAMA (ABP)

**ALIBODAMA Protocol (ABP)** یک پروژهٔ متن‌باز برای طراحی پروتکل ارتباطی اختصاصی است. نسخهٔ فعلی `0.1.0-alpha.1` و در مرحلهٔ آزمایشی است.

## وضعیت فعلی

در این نسخه یک مسیر ارتباطی واقعی در لایهٔ TCP پیاده‌سازی شده است:

- سرور TCP با TLS 1.3 و اعتبارسنجی گواهی سرور.
- گزینهٔ `--addr` در کلاینت، آدرس IP یا نام دامنه به همراه پورت را می‌پذیرد و DNS را با محدودیت زمانی resolve می‌کند.
- کلاینت خط فرمان برای تست ارتباط و ارسال/دریافت داده.
- فورواردکنندهٔ TCP برای هدایت یک پورت محلی به مقصد مجاز روی سرور.
- پراکسی محلی SOCKS5 با پشتیبانی از CONNECT و UDP ASSOCIATE؛ دیتاگرام‌های UDP داخل کانال TLS رمزگذاری‌شده منتقل می‌شوند.
- احراز هویت با ۱ تا ۲۵۶ توکن تصادفی فعال (هرکدام ۳۲ تا ۵۱۲ بایت) که داخل کانال TLS ارسال می‌شوند؛ همهٔ توکن‌ها سیاست allowlist یکسان دارند.
- allowlist سمت سرور برای مقصدهای دقیق IP:Port.
- محدودیت ۱۲۸ اتصال هم‌زمان و حداکثر ۱ مگابایت برای payload هر فریم.
- تست‌های واحد و یکپارچه؛ اجرای واقعی هر چهار باینری سرور، کلاینت، فوروارد و SOCKS برای مسیرهای Echo، TCP و UDP در CI روی Linux، Windows و macOS.

**این نسخه VPN سراسری نیست.** هنوز TUN/TAP و مسیریابی بسته‌های IP وجود ندارد. UDP برنامه‌ها فقط از طریق SOCKS5 UDP ASSOCIATE و درون TLS/TCP منتقل می‌شود؛ تونل خام UDP یا مسیریابی تمام ترافیک دستگاه پیاده‌سازی نشده است. اپلیکیشن Android، رابط گرافیکی Windows، کلاینت VPN سیستم‌عامل macOS یا پنل مدیریت کاربران نیز وجود ندارد.

## نصب نسخهٔ منتشرشده

گردش‌کار انتشار، پنج ابزار خط فرمان را برای Linux x86_64 و ARM64، Windows x86_64 و macOS Intel و Apple Silicon بسته‌بندی می‌کند. هر بسته checksum از نوع SHA-256 و گواهی منشأ ساخت GitHub دارد. نصب‌کنندهٔ Linux/macOS معماری دستگاه را تشخیص می‌دهد و بستهٔ متناظر را انتخاب می‌کند.

**هنوز هیچ Release باینری منتشر نشده است.** پس از اجرای موفق گردش‌کار انتشار با یک تگ نسخه، می‌توانید اسکریپت مربوط به سیستم‌عامل خود را دریافت و اجرا کنید. برای نسخه‌های آزمایشی، تگ دقیق را وارد کنید:

Linux و macOS:

```bash
curl --fail --location --output install.sh https://raw.githubusercontent.com/Alibodama/ABP-Protocol/main/scripts/install.sh
bash install.sh v0.1.0-alpha.3
```

Windows PowerShell:

```powershell
Invoke-WebRequest https://raw.githubusercontent.com/Alibodama/ABP-Protocol/main/scripts/install.ps1 -OutFile .\\install.ps1
powershell -ExecutionPolicy Bypass -File .\\install.ps1 -Version v0.1.0-alpha.3
```

در Linux/macOS مسیر پیش‌فرض نصب `~/.local/bin` است و با `ABP_INSTALL_DIR` قابل تغییر است. در Windows فایل‌ها در مسیر Programs کاربر نصب می‌شوند و به PATH همان کاربر افزوده می‌شوند. پس از نصب ترمینال را دوباره باز کنید. این ابزارها Relay خط فرمان هستند و VPN سراسری یا درایور TUN/TAP نصب نمی‌کنند.

## پیش‌نیازها

برای ساخت سورس به Rust نسخهٔ 1.88 یا بالاتر به همراه `rustfmt` و `clippy` نیاز دارید. برای ساخت گواهی آزمایشی نیز OpenSSL لازم است.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --bins --release
```

## ساخت گواهی آزمایشی

برای تست محلی، یک CA آزمایشی و گواهی سرور با SAN بسازید:

```bash
openssl req -x509 -newkey rsa:3072 -nodes -keyout ca.key.pem \
  -out ca.crt.pem -days 365 -subj "/CN=ABP Test Root CA" \
  -addext "basicConstraints=critical,CA:TRUE" \
  -addext "keyUsage=critical,keyCertSign,cRLSign"

openssl req -new -newkey rsa:2048 -nodes -keyout server.key.pem \
  -out server.csr.pem -subj "/CN=localhost"

cat > server.ext <<'EOF'
basicConstraints=critical,CA:FALSE
keyUsage=critical,digitalSignature,keyEncipherment
extendedKeyUsage=serverAuth
subjectAltName=DNS:localhost,IP:127.0.0.1
EOF

openssl x509 -req -in server.csr.pem -CA ca.crt.pem -CAkey ca.key.pem \
  -CAcreateserial -out server.crt.pem -days 90 -sha256 -extfile server.ext
```

برای سرور واقعی از گواهی معتبر و قابل اعتماد برای کلاینت‌ها استفاده کنید. گواهی آزمایشی بالا فقط برای تست محلی است.

## اجرای سرور و کلاینت Echo

در سیستم سرور، توکن تصادفی بسازید و سرور را اجرا کنید:

```bash
export ABP_SERVER_TOKENS="$(openssl rand -hex 32),$(openssl rand -hex 32)"
cargo run --release -p abp-node --bin abp-server -- \
  --listen 0.0.0.0:8443 --cert server.crt.pem --key server.key.pem
```

در سیستم کلاینت، همان توکن را تنظیم کنید:

```bash
export ABP_TOKEN="same-random-server-token"
cargo run --release -p abp-node --bin abp-client -- \
  --addr vpn.example.com:8443 --server-name vpn.example.com \
  --ca trusted-ca.pem --message "hello from ABP"
```

در تست محلی می‌توانید به جای `vpn.example.com` از `127.0.0.1:8443` و نام سرور `localhost` استفاده کنید و فایل `ca.crt.pem` را به عنوان CA بدهید.

## فوروارد TCP به یک مقصد مجاز

مدیر سرور باید مقصدهای قابل دسترسی را به صورت IP:Port دقیق مشخص کند. سرور نام دامنه را به عنوان مقصد نمی‌پذیرد:

```bash
export ABP_SERVER_TOKEN="$(openssl rand -hex 32)"
export ABP_ALLOWED_TARGETS="203.0.113.25:443,198.51.100.10:80"
cargo run --release -p abp-node --bin abp-server -- \
  --listen 0.0.0.0:8443 --cert server.crt.pem --key server.key.pem
```

در کلاینت:

```bash
export ABP_TOKEN="same-random-server-token"
cargo run --release -p abp-node --bin abp-forward -- \
  --local 127.0.0.1:18080 --addr vpn.example.com:8443 \
  --server-name vpn.example.com --ca trusted-ca.pem \
  --remote 203.0.113.25:443
```

اتصال به `127.0.0.1:18080` به مقصد تنظیم‌شده از طریق سرور ABP منتقل می‌شود. مقصد باید دقیقاً در `ABP_ALLOWED_TARGETS` وجود داشته باشد. آدرس‌های مستندات بالا نمونه هستند؛ آن‌ها را با مقصد واقعی و مجاز خود جایگزین کنید.

## اجرای پراکسی SOCKS5

در سرور، چند مقصد مجاز را با کاما جدا کنید:

```bash
export ABP_ALLOWED_TARGETS="203.0.113.25:443,198.51.100.10:80"
```

در کلاینت:

```bash
export ABP_TOKEN="same-random-server-token"
cargo run --release -p abp-node --bin abp-socks -- \
  --local 127.0.0.1:1080 --addr vpn.example.com:8443 \
  --server-name vpn.example.com --ca trusted-ca.pem
```

در تنظیمات برنامهٔ موردنظر، پراکسی SOCKS5 را روی `127.0.0.1:1080` قرار دهید. Listenerهای SOCKS5 و TCP forward احراز هویت محلی ندارند؛ بنابراین کد آن‌ها bind روی هر آدرس غیر loopback را رد می‌کند.

**محدودیت‌های SOCKS5:** CONNECT و UDP ASSOCIATE پشتیبانی می‌شوند؛ BIND و fragmentation در UDP (فیلد FRAG) پشتیبانی نمی‌شوند. دیتاگرام UDP داخل همان TLS/TCP حمل می‌شود و سرور listener عمومی UDP جداگانه باز نمی‌کند. مقصدهای UDP نیز باید دقیقاً در allowlist سرور مجاز باشند؛ نام دامنه از داخل TLS به سرور می‌رسد و همان‌جا resolve می‌شود. SOCKS5 و TCP forward محلی احراز هویت جداگانه ندارند؛ برنامه‌ها به‌صورت فنی bind روی آدرس غیر loopback را رد می‌کنند و فقط `127.0.0.1` یا `::1` مجاز است. در CONNECT، نام دامنه در دستگاه کلاینت resolve می‌شود و IP نهایی باید در allowlist سرور مجاز باشد. در UDP ASSOCIATE، نام دامنه داخل دیتاگرام از کانال TLS به سرور می‌رسد و سرور آن را resolve می‌کند؛ IP:Port انتخاب‌شده باید در allowlist باشد.

## اجرای باینری‌ها در Windows

باینری‌های Windows خروجی خط فرمان هستند و رابط گرافیکی ندارند. در PowerShell ابتدا توکن را تنظیم کنید:

```powershell
$env:ABP_TOKEN = "same-random-server-token"
.\abp-client.exe --addr 127.0.0.1:8443 --server-name localhost --ca ca.crt.pem --message "hello from Windows"
```

برای اجرای SOCKS5:

```powershell
$env:ABP_TOKEN = "same-random-server-token"
.\abp-socks.exe --local 127.0.0.1:1080 --addr vpn.example.com:8443 --server-name vpn.example.com --ca trusted-ca.pem
```

## اجرای سرور با Docker

در ریشهٔ مخزن ایمیج سرور را بسازید:

```bash
docker build -t alibodama/abp-server:0.1.0-alpha.1 .
```

گواهی، کلید خصوصی و توکن را هنگام اجرا و از طریق volume و متغیر محیطی امن تزریق کنید؛ Secret را داخل image قرار ندهید. نمونهٔ کامل اجرای Docker در README انگلیسی ریشهٔ مخزن آمده است.

این image فقط سرور TCP را بسته‌بندی می‌کند و VPN سراسری یا کلاینت Android/Windows ایجاد نمی‌کند.

## نصب سرور Linux با systemd

نمونهٔ سرویس سخت‌سازی‌شده در پوشهٔ `systemd/` موجود است. راهنما را در [systemd/README.md](../../systemd/README.md) بخوانید. فایل محیطی باید شامل `ABP_LISTEN`، `ABP_CERT`، `ABP_KEY`، `ABP_SERVER_TOKENS` و در صورت نیاز `ABP_ALLOWED_TARGETS` باشد. برای سازگاری، `ABP_SERVER_TOKEN` نیز برای یک توکن پشتیبانی می‌شود. فایل محیطی و کلید خصوصی باید فقط در اختیار حساب‌های مجاز باشند.

## ساختار امنیتی

- کانال دادهٔ فعلی بر TLS 1.3 کتابخانهٔ rustls متکی است.
- کلاینت زنجیرهٔ گواهی و نام سرور را بررسی می‌کند؛ اعتبارسنجی TLS را غیرفعال نکنید.
- هر توکن باید تصادفی و بین ۳۲ تا ۵۱۲ بایت باشد و نباید در کد، مخزن یا آرگومان خط فرمان قرار گیرد. می‌توان ۱ تا ۲۵۶ توکن را با کاما در `ABP_SERVER_TOKENS` تعریف کرد؛ حذف توکن از فهرست و Restart سرور آن را باطل می‌کند. این توکن‌ها هویت یا سیاست مقصد مستقل ندارند.
- سرور فقط به مقصدهای دقیق IP:Port موجود در allowlist متصل می‌شود.
- رمزنگاری ChaCha20-Poly1305 در crate جداگانهٔ `abp-crypto` آزمایشی است و به مسیر فعال TCP وصل نشده است.
- پروژه هنوز ممیزی امنیتی مستقل نشده است.

## موارد پیاده‌سازی‌نشده

- VPN سراسری، TUN/TAP و مسیریابی بسته‌های IP.
- QUIC و VPN سراسری مبتنی بر TUN/TAP.
- هویت مستقل کاربران، سیاست مقصد مستقل برای هر توکن، لغو زنده بدون Restart و API مدیریتی.
- برنامهٔ Android مبتنی بر VPNService.
- رابط گرافیکی Windows.
- کلاینت Linux مبتنی بر TUN و افزونهٔ macOS Network Extension.
- پنل مدیریت، آمار عملیاتی و کنترل سهمیهٔ کاربران.

این موارد در نقشهٔ راه پروژه ثبت شده‌اند و تا زمان پیاده‌سازی و تست واقعی نباید قابلیت تکمیل‌شده تلقی شوند.

## مجوز

Apache License 2.0. فایل مجوز در ریشهٔ مخزن با نام `LICENSE` قرار دارد.

## به‌روزرسانی 0.1.0-alpha.2

این نسخه هنوز آزمایشی است و VPN سیستمی نیست.

- فایل پیکربندی TOML با دستور `abp-manager validate` بررسی می‌شود. توکن را داخل فایل نگذارید.
- سرور می‌تواند روی آدرس loopback وضعیت شمارنده‌ها را نشان دهد: `abp-manager status --addr 127.0.0.1:9090`.
- برنامه گرافیکی ویندوز، کلاینت Android با VPNService، و تونل TUN لینوکس هنوز ساخته نشده‌اند.
- اعداد بنچمارک فقط زمان کدگذاری فریم در حافظه هستند، نه سرعت شبکه. جزئیات در `docs/benchmarks.md`.
