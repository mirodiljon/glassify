# Glassify 2.0

Rust 2021, Win32, x64. Windows uchun suzuvchi boshqaruv panellari.

## Manbadan yig‘ish

Rust 1.88.0, x86_64-pc-windows-gnu, MinGW-w64 GCC va windres bilan yig‘ilgan.
Windowsda GNU vositalari PATH yo‘lida mavjud bo‘lsa, Kod papkasida quyidagi
buyruqlarni ishga tushiring.

```powershell
rustup target add x86_64-pc-windows-gnu
cargo build --release --locked --target x86_64-pc-windows-gnu
cargo test --release --locked --target x86_64-pc-windows-gnu
```

Natija target/x86_64-pc-windows-gnu/release/glassify.exe fayliga yoziladi.
Fonlar papkasini ilova yoniga qo‘ying. Bog‘liqliklar Cargo.lock da belgilangan.
Tayyor EXE ni GitHub relizlaridan yuklab olish mumkin, uni ishga tushirishga Rust kerak emas.

## Tuzilishi

- src/model.rs foydalanuvchi sozlamalari, Oqim 1.0 dan ko‘chirish, qidiruv,
  sanalar, taymer va vazifalar uchun javob beradi.
- src/glass.rs shrift va belgilar keshini, fon, yorug‘lik, shisha chetlari
  va alfa aralashtirishni amalga oshiradi.
- src/ui.rs har bir oyna ko‘rinishi va tugma sohalarini hisoblaydi.
- src/win/mod.rs Windows xabarlari, kiritish, ishchi oqimlar va yangilanish
  davriyligini boshqaradi. Animatsiya yo‘qligida oynalar o‘zgarish bo‘yicha chiziladi.
- src/win/window.rs har oyna uchun avval yaratilgan DIB buferini qayta ishlatadi.
- src/win/system.rs joriy foydalanuvchining avtostarti, ilovalar, audio,
  WMI yorqinligi, disk, xotira va Open-Meteo so‘rovlarini boshqaradi.
- src/win/player.rs mahalliy audio hamda tizim pleyeri bilan ishlaydi.
- src/tests.rs avtomatik sinovlarni o‘z ichiga oladi. Ular kompyuterni
  o‘chirmaydi va Windows ro‘yxatiga yozmaydi.
- src/preview.rs Linuxda namunaviy ma’lumotlarni ayni chizish kodi bilan
  tasvirlaydi. Linuxda Kod papkasidan cargo run --release orqali PNG fayllari
  yaratiladi. --demo parametri standart chiqishga 1440×900 RGB24, 60 kadr/s
  video kadrlarini yuboradi.

## Avtomatik ishga tushish

Interaktiv birinchi ishga tushishda HKCU\Software\Microsoft\Windows\CurrentVersion\Run
ichidagi Glassify qiymati EXE manziliga va --login argumentiga o‘rnatiladi.
Sozlamalardan o‘chirilganda aynan shu qiymat o‘chadi. Administrator huquqi,
xizmat yoki rejalashtirilgan topshiriq talab qilinmaydi.

## Manbalar

- https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-updatelayeredwindow
- https://learn.microsoft.com/en-us/windows/win32/wmicoreprov/wmisetbrightness-method-in-class-wmimonitorbrightnessmethods
- https://open-meteo.com/en/docs

Inter shrifti va Lucide belgilarining litsenziyalari art papkasida.
