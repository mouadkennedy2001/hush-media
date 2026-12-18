# hush-media

[![build](https://github.com/mouadkennedy2001/hush-media/actions/workflows/build.yml/badge.svg)](https://github.com/mouadkennedy2001/hush-media/actions/workflows/build.yml)
[![release](https://img.shields.io/github/v/release/mouadkennedy2001/hush-media)](https://github.com/mouadkennedy2001/hush-media/releases)
[![downloads](https://img.shields.io/github/downloads/mouadkennedy2001/hush-media/total)](https://github.com/mouadkennedy2001/hush-media/releases)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![rust](https://img.shields.io/badge/Rust-1.77%2B-orange.svg?logo=rust)](https://www.rust-lang.org/)
[![tauri](https://img.shields.io/badge/Tauri-2-24c8db.svg?logo=tauri)](https://tauri.app/)
[![platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux-lightgrey.svg)](https://github.com/mouadkennedy2001/hush-media/releases)

متصفح سطح مكتب خفيف وخاص، يفتح خمس منصات فقط: Instagram و YouTube و TikTok و Facebook و GitHub.
مبني بـ **Tauri 2 + Rust**، ويستخدم محرك النظام (WebView2 على ويندوز، WebKitGTK على لينكس) بدلاً من تضمين Chromium. الواجهة بلا إطار عمل JavaScript، وتصميمها مأخوذ من Adwaita مع وضعين فاتح وداكن.

[English below](#english)

## لقطات

| الصفحة الرئيسية | التنزيلات |
|---|---|
| ![الصفحة الرئيسية](docs/assets/home.png) | ![التنزيلات](docs/assets/downloads.png) |

![الإعدادات](docs/assets/settings.png)

## ما يميزه

- **خمس منصات فقط:** فلتر تنقّل وبروكسي محلي يمنع بقية النطاقات، مع إمكانية تخفيف القيد من الإعدادات.
- **حاويات حسابات مستقلة:** لكل حاوية مجلد بيانات خاص بها (كوكيز و `localStorage` و `IndexedDB` منفصلة)، مثل حاويات Firefox.
- **حظر الإعلانات والمتعقبين:** بروكسي `CONNECT` محلي يحجب النطاقات المعروفة قبل تحميل أي مورد، مع قائمة مخصصة وتنظيف إضافي للـ DOM.
- **تنزيل الفيديو:** yt-dlp و ffmpeg يُحمّلان من مصادرهما الرسمية عند أول طلب، مع اختيار 1080p أو 720p أو MP3 وشريط تقدم.
- **استهلاك منخفض:** لا Electron ولا Chromium مُضمَّن، وخيار «أقل استهلاك للرام» يغلق الحاوية غير النشطة لتحرير ذاكرتها.
- **واجهة Adwaita:** هيدر بار وشريط جانبي وبطاقات ومفاتيح تبديل وأيقونات SVG، بلا مكتبات واجهة.

## التثبيت

### ويندوز

```powershell
powershell -ExecutionPolicy Bypass -File scripts/install.ps1
```

أو نزّل ملف MSI/NSIS من [صفحة الإصدارات](https://github.com/mouadkennedy2001/hush-media/releases). المثبّت يبني من المصدر، ويثبّت WebView2 إن لزم، ويضيف اختصاراً لقائمة التطبيقات.

### لينكس

```bash
bash scripts/install.sh
```

يتطلب `webkit2gtk-4.1` و `gtk3` و `libayatana-appindicator3`. المثبّت يبني التطبيق ويضيف ملف `.desktop`.

### من المصدر

```bash
# المتطلبات: Rust 1.77+، و Tauri CLI 2
cargo install tauri-cli --version '^2' --locked

cargo tauri dev        # تطوير
cargo tauri build      # MSI / NSIS على ويندوز، deb / AppImage على لينكس
```

Node.js غير مطلوب؛ الواجهة ملفات HTML/CSS/JS ثابتة في `ui/`.

## الاستخدام

1. شغّل التطبيق، وستظهر الصفحة الرئيسية.
2. اختر منصة من الشريط الجانبي أو اكتب عنواناً في شريط العنوان.
3. أضف حاوية (`+`) لتسجيل الدخول بحساب مختلف؛ الجلسات معزولة تماماً.
4. افتح «التنزيلات» لتنزيل فيديو، أو «الإعدادات» لضبط الحظر والمظهر والأدوات.

## الإعدادات

| الخيار | الأثر |
|---|---|
| حظر الإعلانات والمتعقبين | قائمة نطاقات تُحجب على مستوى البروكسي. |
| وضع الحظر الصارم | السماح للمنصات الخمس وملحقاتها الضرورية فقط. |
| أقل استهلاك للرام | إغلاق webview للحاوية غير النشطة مع بقاء جلسة الدخول. |
| قائمة الحظر المخصصة | نطاق واحد في كل سطر؛ يُطبّق قبل القواعد المدمجة. |
| مجلد التنزيلات | فارغاً = مجلد بيانات التطبيق الافتراضي. |

## بنية المشروع

```text
src-tauri/src/
  main.rs        النافذة، الويبفيوهات، الأوامر، التخطيط
  filter.rs      قوائم السماح والحظر للنطاقات
  proxy.rs       بروكسي HTTP/CONNECT محلي
  containers.rs  حفظ الحاويات وإدارتها
  downloader.rs  yt-dlp / ffmpeg وقائمة التنزيلات
  state.rs       حالة التطبيق والإعدادات
ui/              واجهة HTML/CSS/JS خفيفة
ui/js/bridge.js  جسر Tauri وأيقونات SVG المشتركة
scripts/         مثبّتا ويندوز ولينكس
```

## الخصوصية

التنقّل يمر عبر بروكسي محلي على `127.0.0.1`؛ لا يوجد خادم خارجي للتطبيق ولا تتبّع لاستخدامك. الأدوات الخارجية (yt-dlp و ffmpeg) تُنزَّل من مصادرها الرسمية فقط عند طلبها، والفيديو يُنزَّل مباشرة من المصدر.

## ملاحظات

- هذا ليس متصفحاً مبنياً من الصفر؛ هو واجهة فوق محرك النظام، لذا تعتمد بعض المواقع على إصدار WebView2/WebKitGTK المثبّت.
- حظر الإعلانات قائم على النطاقات، لا على فلترة عناصر متقدمة لكل موقع.
- على لينكس، X11 يعطي أفضل محاذاة للوحة الداخلية؛ على Wayland قد تختلف قليلاً حسب مدير النوافذ.
- جودة الفيديو تعتمد على ما يوفره yt-dlp والموقع.

## English

A lightweight Tauri 2 desktop browser restricted to Instagram, YouTube, TikTok, Facebook and GitHub. It uses the system webview instead of bundling Chromium, with isolated account containers, a local ad/tracker proxy, yt-dlp + ffmpeg downloads, and an Adwaita-styled UI. Windows and Linux are supported.

## الترخيص

MIT — انظر [LICENSE](LICENSE).
