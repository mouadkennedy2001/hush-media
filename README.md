# hush-media

متصفح سطح مكتب **خفيف وخاص** يعمل فقط على خمس منصات: Instagram، YouTube، TikTok، Facebook و GitHub.
مبني بـ **Tauri 2 + Rust**، بواجهة مستوحاة من **GNOME / Adwaita**، ويستخدم محرك النظام (WebView2 على ويندوز، WebKitGTK على لينكس) بدلاً من حزم Chromium كاملة — لذلك استهلاك الرام أقل بكثير من Electron.

[English summary below](#english)

## المميزات

| الميزة | كيف تعمل |
|---|---|
| **خمس منصات فقط** | فلتر تنقل + بروكسي محلي يمنع أي نطاق آخر (قابل للتعطيل من الإعدادات). |
| **حاويات حسابات** | كل حاوية لها مجلد بيانات مستقل (`data_directory`)، أي كوكيز و localStorage و IndexedDB منفصلة تماماً — مثل حاويات Firefox / بروفايلات Brave. |
| **مانع إعلانات** | بروكسي `CONNECT` محلي يحجب نطاقات الإعلانات والمتعقبين قبل تحميل أي مورد، مع قائمة مخصصة قابلة للتحرير وتنظيف إضافي للـ DOM. |
| **yt-dlp + ffmpeg** | تنزيل تلقائي للأدوات من مصادرها الرسمية عند الطلب، ودعم جودات 1080p/720p/صوت MP3 مع شريط تقدم. |
| **خفيف** | لا يوجد إطار عمل JS، لا Electron، لا Chromium مُضمَّن. خيار «أقل استهلاك للرام» يغلق حاوية غير النشطة ويحرر ذاكرتها. |
| **تصميم GNOME** | هيدر بار، شريط جانبي، بطاقات، مفاتيح تبديل، وألوان Adwaita مع وضع فاتح/داكن. |

## البناء والتشغيل

### المتطلبات
- Rust 1.77+ و Node.js (اختياري — لا توجد حزم npm مطلوبة)
- ويندوز: [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)
- لينكس: `webkit2gtk-4.1`, `gtk3`, `libayatana-appindicator3`

```bash
cargo install tauri-cli --version '^2' --locked

# تطوير
cargo tauri dev

# بناء نسخة الإصدار ( MSI / NSIS على ويندوز، deb / AppImage على لينكس )
cargo tauri build
```

### تثبيت جاهز
- ويندوز: `powershell -ExecutionPolicy Bypass -File scripts/install.ps1`
- لينكس: `bash scripts/install.sh`

المثبّت يبني من المصدر، يثبّت WebView2 إن لزم، ويضيف اختصاراً لقائمة التطبيقات.

## الاستخدام
1. ابدأ التطبيق → ستظهر صفحة البداية.
2. اختر منصة من الشريط الجانبي أو اكتب عنواناً في شريط العنوان.
3. أضف حاوية جديدة (`+`) لتسجيل الدخول بحساب آخر — كل حاوية معزولة تماماً.
4. افتح «التنزيلات» لتنزيل فيديو، أو «الإعدادات» لضبط الحظر والأدوات.

## بنية المشروع

```
src-tauri/src/
  main.rs        إعداد النافذة، الويبفيوهات، الأوامر، التخطيط
  filter.rs      قوائم السماح/الحظر للنطاقات
  proxy.rs       بروكسي HTTP/CONNECT محلي
  containers.rs  حفظ وإدارة الحاويات
  downloader.rs  yt-dlp / ffmpeg والتنزيلات
  state.rs       حالة التطبيق وإعداداته
ui/              واجهة HTML/CSS/JS خفيفة بلا إطار عمل
scripts/         مثبّتا ويندوز ولينكس
```

## ملاحظات مهمة
- هذه ليست نواة متصفح من الصفر؛ إنها واجهة متصفح فوق محرك النظام. المواقع المعقدة قد تعتمد على إصدار WebView2/WebKitGTK المثبّت.
- حظر الإعلانات يعتمد على النطاقات (مثل قائمة hosts في uBlock)، وليس على فلترة عناصر متقدمة لكل موقع.
- على لينكس، X11 يعطي أفضل محاذاة للواجهة؛ على Wayland قد تختلف محاذاة اللوحات الداخلية حسب مدير النوافذ.
- جودة الفيديو تعتمد على ما يوفره yt-dlp والموقع.

## English

A lightweight Tauri 2 desktop browser limited to Instagram, YouTube, TikTok, Facebook and GitHub. It uses the system webview (WebView2 / WebKitGTK) instead of bundling Chromium, so RAM usage stays low. It includes isolated account containers (separate webview data directories), a local HTTP/CONNECT ad and tracker blocker, yt-dlp + ffmpeg integration, and a GNOME/Adwaita-styled UI. Windows and Linux are supported; install scripts are in `scripts/`.

## الترخيص
MIT — انظر [LICENSE](LICENSE).
