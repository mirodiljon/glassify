<p align="center">
  <img src="docs/logo.png" width="96" alt="Glassify belgisi">
</p>

<h1 align="center">Glassify</h1>

<p align="center">
  Windows 10 va 11 uchun suzuvchi shisha panellar.<br>
  Ilovalar, fokus taymeri, musiqa, ob-havo va tizim boshqaruvi bitta chiroyli oynada.
</p>

<p align="center">
  <a href="https://github.com/mirodiljon/glassify/raw/main/yuklab-olish/Glassify_Windows_x64.zip"><b>⬇ Yuklab olish (Windows x64, ZIP)</b></a>
</p>

![Glassify asosiy paneli](docs/ekran/asosiy.jpg)

---

## Bu nima?

Glassify ish stoli ustida turadigan yuqori va pastki shisha panellar hamda katta
boshqaruv oynasini beradi. Dastur Rust tilida, to‘g‘ridan-to‘g‘ri Win32 API
orqali yozilgan. O‘rnatgich ham, administrator huquqi ham kerak emas: papkani
chiqarib, `Glassify.exe` ni ishga tushirish kifoya. Interfeys to‘liq o‘zbek
tilida.

Glassify avval **Oqim 1.0** nomi bilan chiqqan. 2.0 versiya birinchi ishga
tushishda Oqim sozlamalarini o‘qib oladi, eski faylni o‘zgartirmaydi.

## Imkoniyatlar

- **Shisha panellar.** Shaffoflik, fon xiraligi, panel o‘lchami va animatsiya
  tezligi (Tez, Ravon, Sekin, O‘chiq) sozlanadi. Ish stoli fon rasmi yoki
  mavzu rangi ishlatiladi.
- **Ilovalar va qidiruv.** Ilovani nomi bo‘yicha toping, pastki panelga
  8 tagacha ilova mahkamlang. Qidiruv maydoni `12 × 3` kabi oddiy misollarni
  ham hisoblaydi. Windows fayl qidiruvini va brauzerni bir bosishda ochadi.
- **Fokus va vazifalar.** 5–90 daqiqalik fokus taymeri, 5 daqiqa tanaffus va
  15 daqiqa dam olish. Vazifalar ro‘yxati bajarilgan holat bilan.
- **Musiqa.** MP3 va WAV fayllarni mahalliy ijro etish yoki tizim pleyeriga
  buyruq yuborish.
- **Boshqaruv markazi.** Ovoz, mos noutbuklarda ekran yorqinligi, Wi-Fi,
  Bluetooth, hotspot va ekran sozlamalari. Qayta yuklash, hisobdan chiqish va
  o‘chirish tasdiqdan keyin bajariladi.
- **Taqvim, soat va tizim ko‘rsatkichlari.** Yon vidjet bosh oyna yopilganda
  soat, CPU, RAM va disk bandligini ko‘rsatadi.
- **Ob-havo.** O‘zbekistonning 14 shahridan birini tanlang. Ma’lumot
  [Open-Meteo](https://open-meteo.com/) xizmatidan olinadi.
- **Rejimlar.** Standart, Sokin (faqat bitta tugma qoladi) va O‘yin (ixcham
  panel).
- **Mavzular va 7 fon rasmi.** `Fonlar` papkasida ish stoli uchun tayyor
  fonlar bor: Okean, Muz, Lavanda, Yalpiz, Atirgul, O‘rik va Grafit.

## Ko‘rinishlar

| Ilovalar va qidiruv | Fokus va vazifalar |
| --- | --- |
| ![Ilovalar](docs/ekran/ilovalar.jpg) | ![Fokus va vazifalar](docs/ekran/fokus.jpg) |
| **Boshqaruv markazi** | **Sozlamalar** |
| ![Boshqaruv markazi](docs/ekran/boshqaruv.jpg) | ![Sozlamalar](docs/ekran/sozlamalar.jpg) |
| **Mavzular** | **Musiqa** |
| ![Mavzular](docs/ekran/mavzular.jpg) | ![Musiqa](docs/ekran/musiqa.jpg) |

Rasmlar ilovaning o‘z chizish kodi (`Kod/src/preview.rs`) bilan namunaviy
ma’lumotlarda chizilgan. Windows’dagi ko‘rinish ekran o‘lchami va sozlamalarga
qarab biroz farq qilishi mumkin.

## Tezkor tugmalar

| Tugmalar | Vazifasi |
| --- | --- |
| `Ctrl` + `Alt` + `D` | Asosiy panel |
| `Ctrl` + `Alt` + `Space` | Ilova va fayl qidiruvi |
| `Ctrl` + `Alt` + `F` | Fokus va vazifalar |
| `Esc` | Ochiq panelni yopish |
| `Enter` | Tanlangan ilovani ochish yoki vazifani saqlash |
| `Ctrl` + `V` | Matn maydoniga qo‘yish |

Tugmalar boshqa dasturda band bo‘lsa, soat yonidagi Glassify belgisini o‘ng
tugma bilan bosing va menyudan kerakli panelni tanlang.

## Yuklab olish va ishga tushirish

1. [Glassify_Windows_x64.zip](https://github.com/mirodiljon/glassify/raw/main/yuklab-olish/Glassify_Windows_x64.zip) faylini yuklab oling. U
   [yuklab-olish](yuklab-olish) papkasida turadi.
2. ZIP ni to‘liq chiqaring va `Glassify` papkasini doimiy joyga, masalan
   Hujjatlar papkasiga ko‘chiring. EXE ni arxiv ichidan ishga tushirmang.
3. `Glassify.exe` ni ikki marta bosing. Oldingi Oqim ishlayotgan bo‘lsa, avval
   uni yoping.
4. Sozlamalar tugmasini bosing. O‘zgarishlar darhol saqlanadi.

Yig‘ilma raqamli imzolanmagan. Shuning uchun Windows SmartScreen “Windows
kompyuteringizni himoya qildi” degan oyna ko‘rsatishi mumkin. Bunda
**Batafsil** → **Baribir ishga tushirish** ni bosing.

To‘liq qo‘llanma arxiv ichidagi [BOSHLASH.txt](BOSHLASH.txt) faylida.

### Avtomatik ishga tushish

Birinchi ochishda Glassify joriy foydalanuvchining avtostart ro‘yxatiga
qo‘shiladi (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`). Uni
**Sozlamalar → Windows bilan ishga tushish** orqali o‘chirish mumkin. Bu faqat
Glassify yozuvini olib tashlaydi.

## Ma’lumotlar va maxfiylik

- Sozlamalar, mahkamlangan ilovalar va vazifalar faqat shu kompyuterda,
  `%LOCALAPPDATA%\Glassify\prefs.json` faylida oddiy matn ko‘rinishida saqlanadi.
  Yonida oldingi saqlashning zaxira nusxasi `prefs.bak` turadi.
- Kutilmagan xato bo‘lsa, uning qisqa tavsifi o‘sha papkadagi `xato.log` ga
  yoziladi. Xatoni tuzatishda yordam berish uchun shu faylni yuborishingiz
  mumkin.
- Shahar tanlangan bo‘lsa, Open-Meteo xizmatiga faqat shahar markazining
  taxminiy koordinatalari yuboriladi. Kompyuterning GPS joylashuvi olinmaydi.
  **Ob-havo → O‘chirish** so‘rovlarni to‘xtatadi.
- Ochiq oynalar yozib olinmaydi.

## Olib tashlash

1. Avtomatik ishga tushishni o‘chiring.
2. **Sozlamalar → Glassifydan chiqish** ni bosing va chiqishni tasdiqlang.
3. Dastur papkasini o‘chiring. Sozlamalar ham kerak bo‘lmasa,
   `%LOCALAPPDATA%\Glassify` papkasini ham o‘chiring.

## Manbadan yig‘ish

Kod `Kod` papkasida. Yig‘ish uchun Rust (1.85 yoki yangiroq),
`x86_64-pc-windows-gnu` nishoni, MinGW-w64 GCC va `windres` kerak.

```powershell
cd Kod
rustup target add x86_64-pc-windows-gnu
cargo build --release --locked --target x86_64-pc-windows-gnu
cargo test --release --locked --target x86_64-pc-windows-gnu
```

Natija `Kod/target/x86_64-pc-windows-gnu/release/glassify.exe` ga yoziladi.
`Fonlar` papkasini EXE yoniga qo‘ying.

Linuxda `Kod` papkasidan `cargo run --release` panellarni o‘sha chizish kodi
bilan PNG fayllarga chizadi. Batafsil ma’lumot [Kod/README.md](Kod/README.md)
faylida.

### Loyiha tuzilishi

```
BOSHLASH.txt        Foydalanuvchi qo‘llanmasi
Fonlar/             7 ta ish stoli fon rasmi
Kod/
  Cargo.toml        Loyiha va bog‘liqliklar
  build.rs          Belgi va manifestni EXE ga qo‘shadi
  art/              Shriftlar, belgilar, ikonka va manifest
  src/
    model.rs        Sozlamalar, qidiruv, sanalar, taymer va vazifalar
    glass.rs        Shisha effekti, shriftlar va alfa aralashtirish
    ui.rs           Har bir oyna ko‘rinishi va tugma sohalari
    preview.rs      Linuxda namunaviy ko‘rinishlarni chizish
    tests.rs        Avtomatik sinovlar
    win/            Windows oynalari, tizim, audio va pleyer
```

## O‘zgarishlar

**2.1.0**
- Vidjetlar ish stolida doim ko‘rinib turadi: Win + D bosilganda yoki ish
  stoliga bosilganda panellar va yon vidjet ish stoli ustiga qaytadi.
- Yon vidjet endi standart holatda yoqilgan. Oldingi versiyadan o‘tganda u bir
  marta yoqiladi, keyin uni Sozlamalardan o‘chirib qo‘ysangiz, o‘chiq qoladi.
- Glassify tasodifan yopilmaydi: “Glassifydan chiqish” endi tasdiq so‘raydi,
  Alt + F4 esa faqat ochiq panelni yopadi.
- Kutilmagan xato bo‘lsa, Glassify o‘zi qayta ishga tushadi va xato haqida
  `%LOCALAPPDATA%\Glassify\xato.log` fayliga yozib qo‘yadi.
- Windows yuklanayotganda soat yonidagi belgi qo‘shilmay qolsa, Glassify uni
  qayta qo‘shadi.
- EXE ZIP arxiv ichidan ochilsa, Glassify arxivni chiqarib olishni eslatadi.
  Aks holda Windows u nusxani o‘chirib, avtostart ishlamay qolardi.
- Kompyuterni qayta yuklash yoki o‘chirishda qora oyna ko‘rinmaydi.

**2.0.1**
- `prefs.json` buzilsa, sozlamalar o‘chib ketmaydi: fayl `prefs.broken.json`
  nomi bilan chetga olinadi va oxirgi yaxshi nusxa (`prefs.bak`) tiklanadi.
  Saqlashda fayl diskka to‘liq yozilib, keyin almashtiriladi.
- Vazifalar dispetcherida o‘chirilgan avtostart Sozlamalarda ham o‘chiq ko‘rinadi.
  Sozlamalardan qayta yoqsangiz, dispetcherdagi taqiq ham olib tashlanadi.
- Tezkor tugmani boshqa dastur band qilgan bo‘lsa, Glassify buni aytadi va
  menyuda o‘sha tugmani ko‘rsatmaydi.
- Tugmalar ustida sichqoncha ko‘rsatkichi endi miltillamaydi.
- Panelning bo‘sh joyida o‘ng tugma menyusini yopganda panel ochiq qoladi.

**2.0**
- Birinchi ochiq versiya.

## Holati

Mantiq va chizish sinovlari Linux muhitida o‘tgan: 14 ta sinov, 112 ta panel
ko‘rinishi ([Kod/SINOV.txt](Kod/SINOV.txt)). Haqiqiy Windows kompyuterida
ishga tushish, tezlik va tizim integratsiyalari hali to‘liq tekshirilmagan.
Xato topsangiz, [Issues](https://github.com/mirodiljon/glassify/issues)
bo‘limida yozib qoldiring.

## Litsenziya

Glassify kodining o‘zi uchun litsenziya hali tanlanmagan. Shu sababli kodni
nusxalash yoki o‘zgartirish uchun muallifdan ruxsat so‘rang.

Loyihadagi uchinchi tomon qismlari o‘z litsenziyalari bilan keladi:

- [Inter](https://github.com/rsms/inter) shrifti: SIL Open Font License 1.1
  ([Kod/art/OFL.txt](Kod/art/OFL.txt))
- [Lucide](https://lucide.dev/) belgilari: ISC License
  ([Kod/art/Lucide.txt](Kod/art/Lucide.txt))
- Rust kutubxonalari: MIT, Apache-2.0 va boshqalar
  ([Kod/Litsenziyalar.txt](Kod/Litsenziyalar.txt))
- Ob-havo ma’lumotlari: [Open-Meteo](https://open-meteo.com/),
  [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)

## Dasturchi haqida

**Mirodiljon Qosimov** tomonidan yaratilgan.

- GitHub: [@mirodiljon](https://github.com/mirodiljon)
- Email: [uz.mqosimov@gmail.com](mailto:uz.mqosimov@gmail.com)

Taklif, savol yoki hamkorlik uchun email orqali bog‘laning.
