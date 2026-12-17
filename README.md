# DraveContrast

Kleurcontrast-checker volgens de WCAG-regels voor toegankelijkheid. Kies een tekstkleur en een achtergrond: de app rekent de contrastverhouding uit, zegt of het voldoende is (AA/AAA) en stelt kleuren voor die wél goed leesbaar zijn. Lokaal en offline, met grote, goed leesbare letters. Onderdeel van de Dravenlock-reeks.

![DraveContrast](snelgids/hoofd.png)

*Categorie: Tools en kantoor · versie 1.0 · nu in Rust: 0,7 MB in plaats van 35 MB*

## 🎬 Uitlegvideo

[![Uitlegvideo DraveContrast](https://dravenlock.nl/video/DraveContrast.jpg)](https://dravenlock.nl/video/DraveContrast.mp4)

[▶ Bekijk de uitlegvideo](https://dravenlock.nl/video/DraveContrast.mp4) (Nederlands, over versie 0.2)

## ⬇️ Downloaden (Windows, niets installeren)

### [👉 Download DraveContrast 1.0](https://github.com/mbrv4ever/DraveContrast/releases/latest)

1. Download het **.zip**-bestand en pak het uit (rechtsklik → **Alles uitpakken...**).
2. Laat **DraveContrast.exe** en **WebView2Loader.dll** samen in de map staan.
3. Dubbelklik op **DraveContrast.exe**.

> Zie je een blauw scherm "Windows heeft uw pc beschermd"? Klik op **Meer informatie** → **Toch uitvoeren**.

## Wat kan het?

- Contrastverhouding met live voorbeeld, en vijf WCAG-uitslagen (AA, AAA, grote tekst, knoppen en iconen).
- **💡 Suggesties**: kant-en-klare voorbeelden met lichtere of donkerdere tekst of achtergrond, net goed (AA) of extra goed (AAA). Klik en klaar.
- **💉 Pipet**: pak een kleur van waar dan ook op je scherm.
- **Kleurenblind**: zo ziet iemand met rood-, groen- of blauwblindheid jouw kleuren, en in grijs.
- **Palet-check**: plak een rijtje kleuren en zie alle combinaties in één tabel.
- **CSS-code** kopiëren of opslaan. Maak leesbaar, verwisselen, huisstijl-stalen.
- Grotere tekst, Nederlands en Engels. Draagbaar.

Snelgids: [Nederlands](DraveContrast-Snelgids.pdf) · [English](DraveContrast-QuickGuide.pdf)

## Vanaf de broncode

Rust (stable), met WebView2 (via `wry`/`tao`). Het scherm en het WCAG-rekenwerk staan in `src/contrast.html`. Bouwen: `cargo build --release --target x86_64-pc-windows-gnu` en zet `WebView2Loader.dll` (uit `webview2-com-sys`) naast de exe.

## Licentie

Vrije software onder de **GNU GPL v3.0** (zie [LICENSE](LICENSE)). Gemaakt door **Dravenlock** (Roger & Claudio). Donaties welkom, nooit verplicht.
