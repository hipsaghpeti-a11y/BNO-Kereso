# 🩺 BNO-10 Kereső

Gyors, **100% offline**, hibatűrő magyar BNO-10 diagnóziskereső **orvosoknak, asszisztenseknek és egészségügyi adminisztrátoroknak** — Windowsra és Androidra.

A teljes hivatalos magyar (NEAK) BNO-10 kódlista — **11 680 tétel, 23 főcsoport, 896 latin név és 3 831 hétköznapi szinonima** — közvetlenül a programba van beágyazva. Nincs internetkapcsolat, nincs regisztráció, nincs várakozás, és **semmilyen betegadatot nem kezel**.

---

## 📥 Letöltés

Töltsd le a legfrissebb kiadást a **[Releases](https://github.com/hipsaghpeti-a11y/BNO-Kereso/releases/latest)** oldalról (vagy a [`releases/`](releases/) mappából):

- 💻 **Windows:** `BNO-10_Kereso.exe` — telepítés nélkül, akár pendrive-ról is azonnal indul
- 📱 **Android:** `BNO-10_Kereso.apk` — zsebben hordozható offline BNO-kereső

---

## 📸 Képernyőképek

| Előtérben kitűzve leletírás közben *(EyeCare)* | Keresés és részletező oldalsáv *(Lotus sötét)* |
| :---: | :---: |
| ![Előtérben kitűzve leletírás közben](assets/screenshots/lelet-iras-eyecare.png) | ![Keresés és részletező oldalsáv](assets/screenshots/talalatok-reszletezo-lotus-dark.png) |

| Mini mód és automatikus elírásjavítás *(Med világos)* | BNO főcsoportok *(Med sötét)* |
| :---: | :---: |
| ![Mini mód és automatikus elírásjavítás](assets/screenshots/mini-elirasjavitas-med-light.png) | ![BNO főcsoportok](assets/screenshots/bno-focsoportok-med-dark.png) |

---

## ⚡ Miért könnyíti meg a mindennapi rendelést?

### 🔎 Akkor is megtalálja, ha sietségben gépelsz
Nem kell fejből tudni a pontos hivatalos megfogalmazást:
- **BNO kód vagy töredék:** `I10`, `j069`, `K35.90+` — ponttal vagy pont nélkül
- **Ékezet nélkül:** `cukorbetegseg`, `tudogyulladas`
- **Elgépelve:** felismeri a felcserélt betűket és a szomszédos billentyűs félreütéseket, majd **sárga sávban** jelzi a javítást
- **Ragozott magyar szavakkal:** pl. *vesegörccsel*, *vakbélgyulladásban*
- **Latin és magyaros kiejtéssel:** `appendicitis` = `apendicitisz`, `pharyngitis` = `faringitisz`, `colitis` = `kolitisz`
- **Hétköznapi elnevezésekkel és BNO-rövidítésekkel:** pl. `k.m.n.`, `m.n.o.`, `fert.`, `bakt.`, `dag.`

### 📋 Egykattintásos másolás a rendelői szoftverbe
- Kattints a **Másolás** gombra → zöld pipa jelzi, máris a vágólapon a kód (`Ctrl+V`).
- Részletező panelben kérheted a **Kód + Név** formátumot is egyszerre.
- **Mini módban** elég magára a találati kártyára kattintani.

### 🖥️ Kényelmesen elfér a rendelői program mellett *(Windows)*
- **Mini mód (`Ctrl+M`):** keskeny, álló sáv (`360×560`), alig foglal helyet
- **Rögzítés felülre (`Ctrl+T`):** mindig szem előtt marad kattintás után is
- **Gyorselérés & Előzmények:** csillagozott kedvencek + legutóbbi 15 másolt kód és keresés
- **4 színtéma** (*Med*, *Lotus*, *EyeCare*, *Rubin*) világos és sötét módban

### ⌨️ Billentyűparancsok *(Windows)*
| Parancs | Művelet |
| :--- | :--- |
| `Ctrl + F` | Ugrás a keresőmezőre |
| `Fel / Le` | Lépegetés a találatok között |
| `Enter` | Kijelölt BNO kód azonnali másolása |
| `Esc` | Keresés és szűrő törlése |
| `Ctrl + T` | Ablak rögzítése felülre / feloldása |
| `Ctrl + M` | Mini ↔ Normál mód váltás |

### 🔒 Adatvédelem
- **100% offline** — nem küld ki semmit a netre, nincs külső AI vagy szerver.
- **Nem kér be és nem tárol betegadatot.**
- A kedvencek, előzmények és téma kizárólag a saját gépeden / telefonodon maradnak.

---

## 📚 További magyar útmutatók

- [Leírás és használati útmutató](docs/1_Leiras_es_Hasznalati_Utmutato.txt)
- [Rendelkezésre álló funkciók](docs/2_Rendelkezesre_Allo_Funkciok.txt)
- [Adatok és bemenetek](docs/3_Program_Data_Adatok_es_Bemenetek.txt)

---

## ⚙️ Technikai háttér — a keresőmotor algoritmusai

A keresőmotor alapértelmezetten **Hybrid Ensemble** módban fut: több, egymást kiegészítő algoritmus eredményeit súlyozza és egyesíti ezredmásodpercek alatt, 100%-ban lokálisan.

| Algoritmus / modul | Mire jó röviden? |
| :--- | :--- |
| **Exact Code Index** | Azonnali találat BNO-kódokra és töredékekre, ponttal vagy pont nélkül. |
| **BM25F** | Többmezős rangsorolás: eltérő súllyal értékeli a kódot, hivatalos nevet, latin nevet és szinonimákat. |
| **SymSpell** | Nagyon gyors helyesírási javítás 1–2 karakteres elgépelésekre, alacsony memóriaigénnyel. |
| **BK-Tree** | Metrikus távolság alapú fuzzy keresés hiányzó, felesleges vagy felcserélt betűkre. |
| **Damerau–Levenshtein** | Pontos szerkesztési távolság mérés (a szomszédos betűcserét is egyetlen hibaként számolja). |
| **QWERTZ-súlyozott távolság** | A magyar billentyűzeten egymás melletti félreütéseket kevésbé bünteti, így életszerűbb javítást ad. |
| **N-gram index** | Részszavak, rövidítések és összetett orvosi szavak töredékeinek megtalálása. |
| **Jaro–Winkler** | A szó eleji egyezést előnyben részesítő hasonlósági mutató (hasznos félbehagyott szavaknál és kódoknál). |
| **Bitap** | Bitműveletes közelítő mintaillesztés rövid kifejezések gyors, hibatűrő kereséséhez. |
| **Magyar tőképző (Stemmer)** | Levágja a gyakori magyar ragokat (*vesegörccsel* → *vesegörcs*). |
| **Fonetikai normalizálás** | Összeköti a latin és magyaros írásmódot (`ph`↔`f`, `c`↔`k`, `ae`↔`e`, stb.). |
| **Szövegnormalizálás** | Ékezet- és írásjel-független összehasonlítás, valamint BNO-rövidítések feloldása. |

### Mappastruktúra

```text
├── windows/     # Windows asztali alkalmazás (Rust, eframe)
├── android/     # Android alkalmazás (Kotlin, Jetpack Compose)
├── data/        # BNO-10 adatállományok (bno_dataset.json, bno.db)
│   └── raw/     # Eredeti forrásfájlok (ZIP, XLSX, DBF)
├── releases/    # Elkészült futtatható fájlok (.exe, .apk)
├── docs/        # Magyar leírások és használati útmutatók
├── assets/      # Logó és képernyőképek
└── tools/       # Webes előnézeti segédeszköz (web_preview.py)
```
