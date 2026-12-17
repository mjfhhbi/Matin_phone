# Matin Phone 📱

پروژهٔ متن‌باز برای استفاده از پیامک و کنترل تماس سیم‌کارت گوشی Samsung Galaxy A8 از طریق iPhone، با ارتباط محلی و بدون نیاز به اینترنت.

## مبنای فنی

کد اصلی فرستندهٔ اندروید، گیرندهٔ iOS، پروتکل BLE، رمزنگاری، جفت‌سازی، همگام‌سازی SMS و کنترل تماس در زیرماژول زیر نگهداری می‌شود:

- Upstream: https://github.com/ehsatn/EZcall
- نسخهٔ دقیق مبنا: `android-0.1.79-0.1.56`
- Commit: `3a06702c911aadcea0dfff2b52a706a59733c038`
- مسیر محلی: `vendor/EZcall`

این نسخه تحت MIT منتشر شده است. تغییرات اختصاصی Matin Phone باید جدا از کد upstream و همراه با حفظ اعلان‌های مجوز ثبت شوند. جزئیات در [UPSTREAM.md](UPSTREAM.md).

## وضعیت دستگاه هدف

| دستگاه | مشخصات | ارزیابی |
| --- | --- | --- |
| Android Sender | Samsung Galaxy A8 SM-A530F/DS، Android 9 | حداقل Android 8 را دارد؛ قابلیت BLE peripheral و سرویس مخابراتی باید روی خود دستگاه تست شود. |
| iPhone Receiver | iPhone 17، iOS 26 | حداقل iOS 16 را دارد؛ نصب نسخهٔ iOS از App Store یا ساخت و امضای Xcode لازم است. |

**محدودیت مهم صدا:** انتقال صدای دوطرفهٔ تماس در مستندات upstream به Android 13+ و سخت‌افزار سازگار نیاز دارد. بنابراین روی Android 9 این قابلیت را قابل اتکا فرض نمی‌کنیم. پیامک و اعلان/کنترل تماس مسیر اصلی این پروژه است.

## دریافت کامل کد

پس از Clone، زیرماژول را نیز دریافت کنید:

```bash
git clone --recurse-submodules https://github.com/mjfhhbi/Matin_phone.git
```

اگر مخزن را قبلاً Clone کرده‌اید:

```bash
git submodule update --init --recursive
```

## ساخت نسخهٔ Android

در ویندوز، پس از نصب Git و JDK 21 و Android SDK 36، از ریشهٔ مخزن اجرا کنید: `powershell -ExecutionPolicy Bypass -File .\\scripts\\build-android.ps1`.

پیش‌نیازها: JDK 21 و Android SDK 36. در ویندوز:

```powershell
cd vendor/EZcall/android
.\gradlew.bat :app:assembleDebug :app:testDebugUnitTest :app:lintDebug
```

APK آزمایشی Sender در مسیر زیر ساخته می‌شود:

`vendor/EZcall/android/app/build/outputs/apk/debug/app-debug.apk`

این خروجی هنوز APK اختصاصی و بازنام‌گذاری‌شدهٔ Matin Phone نیست؛ کد upstream با شناسه و نام برنامهٔ خودش ساخته می‌شود. مرحلهٔ بازنام‌گذاری و حذف سرویس‌های اینترنتی باید جداگانه انجام و تست شود.

## حالت کاملاً آفلاین

ارتباط محلی BLE در طراحی upstream بدون حساب و اینترنت قابل استفاده است. نسخهٔ 0.1.79 همچنین مسیرهای رلهٔ سروری بیشتری برای مواقع شکست اتصال مستقیم معرفی می‌کند؛ این مسیرها به اینترنت وابسته‌اند و در نسخهٔ آفلاین Matin Phone نباید فعال یا استفاده شوند. هیچ SMS، مخاطب یا دادهٔ تماس نباید به سرویس ابری ارسال شود.

## سازگاری آیفون‌های قدیمی

آیفون ۵ و ۶ نه می‌توانند نسخهٔ فعلی گیرنده را اجرا کنند (حداقل iOS 16)، و نه با API عمومی iOS می‌توانند نقش فرستندهٔ سیم‌کارت را با دسترسی کامل به پیامک و تماس انجام دهند. جزئیات: [docs/LEGACY_IPHONE_LIMITS.md](docs/LEGACY_IPHONE_LIMITS.md).

## وضعیت پیاده‌سازی

- [x] مخزن و مستندات اولیه
- [x] اتصال کد upstream با نسخهٔ ثابت و قابل بازتولید
- [x] ثبت مجوز و اطلاعات انتشار
- [ ] ساخت موفق پروژه روی محیط Android SDK
- [ ] بررسی و حذف/غیرفعال‌سازی مسیرهای اینترنتی در نسخهٔ Matin Phone
- [ ] بازنام‌گذاری و تنظیم شناسهٔ برنامه
- [ ] تست BLE و جفت‌سازی روی A8 و iPhone 17
- [ ] تست دریافت و ارسال SMS
- [ ] تست اعلان تماس و پاسخ/رد/پایان تماس
- [ ] آزمون اجرای پس‌زمینه و بازیابی اتصال
- [ ] بررسی امکان صدا (بدون تضمین روی Android 9)

جزئیات و محدودیت‌ها: [docs/STATUS.md](docs/STATUS.md) و [docs/DEVICE_COMPATIBILITY.md](docs/DEVICE_COMPATIBILITY.md).
