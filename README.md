# BNO-10 Kereső

Gyors, offline, hibatűrő magyar **BNO-10 kód- és betegségkereső** alkalmazás **Windows** és **Android** platformra.
A teljes hivatalos magyar BNO-10 adatbázis (11 680 tétel) közvetlenül a programba van beágyazva — nincs szükség internetkapcsolatra vagy telepítésre.

## Letöltés

A kész, futtatható fájlok a [`releases/`](releases/) mappában találhatók:
- **Windows:** `releases/BNO-10_Kereso.exe` (önálló, telepítés nélkül futtatható)
- **Android:** `releases/BNO-10_Kereso.apk`

## Főbb jellemzők

- **100% offline működés** — beágyazott magyar BNO-10 kódlistával
- **Gyors és hibatűrő keresés** — kód, betegség, hétköznapi elnevezés, latin név alapján, ékezet nélkül és elgépeléssel is
- **Több téma** — világos és sötét módok
- **Kedvencek / Gyorselérés** és keresési előzmények (helyben tárolva)
- **Egykattintásos másolás** vágólapra
- **Windows extrák:** Mini mód (`Ctrl+M`), mindig felül rögzítés (`Ctrl+T`), billentyűparancsok

## Mappastruktúra

```text
├── windows/     # Windows asztali alkalmazás (Rust, eframe)
├── android/     # Android alkalmazás (Kotlin, Jetpack Compose)
├── data/        # BNO-10 adatállományok (bno_dataset.json, bno.db)
│   └── raw/     # Eredeti forrásfájlok (ZIP, XLSX, DBF)
├── releases/    # Elkészült futtatható fájlok (.exe, .apk)
├── docs/        # Magyar leírások és használati útmutatók
├── assets/      # Logó és grafikai elemek
└── tools/       # Webes előnézeti segédeszköz (web_preview.py)
```

## Dokumentáció

Részletes magyar útmutatók a [`docs/`](docs/) mappában:
- [Leírás és használati útmutató](docs/1_Leiras_es_Hasznalati_Utmutato.txt)
- [Rendelkezésre álló funkciók](docs/2_Rendelkezesre_Allo_Funkciok.txt)
- [Adatok és bemenetek](docs/3_Program_Data_Adatok_es_Bemenetek.txt)

## Fordítás forráskódból

### Windows (Rust)
```bash
cd windows
cargo build --release
```

### Android (Gradle)
```bash
cd android
./gradlew assembleRelease
```

---

> A program nem kér be, nem tárol és nem küld el semmilyen betegadatot.
