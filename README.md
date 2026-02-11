# Erebor - Rundenbasiertes Roguelike

Ein klassisches rundenbasiertes Roguelike-Spiel mit ASCII-Grafik, entwickelt in Rust mit [ratatui](https://github.com/ratatui-org/ratatui).

## Projektstruktur

Das Projekt ist in zwei separate Crates aufgeteilt:

- **erebor-engine**: Vollständige Roguelike-Engine als wiederverwendbare Bibliothek
  - Entitätenverwaltung (Spieler, Monster, Items)
  - Kartengenerierung (prozedural generierte Dungeons)
  - Kampfsystem
  - Rundenverwaltung
  - Field of View (FOV) Berechnung
  - Input-System (Tastatur-Mapping)
  - UI-Rendering (ratatui-Integration)
  - Spiellogik und State-Management
  
- **erebor**: Minimale ausführbare Binary
  - Haupteinstiegspunkt
  - Terminal-Setup und Event-Loop
  - Dünner Wrapper um die Engine

## Features

- � **Startmenü und Pause-Screen**: Stilisiertes ASCII-Art Logo mit Herr der Ringe Thematik
- 🎮 **Menü-Navigation**: Intuitive Navigation mit WASD oder Pfeiltasten- 🎨 **Thematische Anpassbarkeit**: Menütexte und Logo sind in der Game-Binary anpassbar- �📜 Prozedural generierte Dungeons mit Räumen und Korridoren
- 👹 Verschiedene Monstertypen (Goblins, Orks, Trolle)
- ⚔️ Rundenbasiertes Kampfsystem
- 👁️ Field of View (Sichtfeld) mit dynamischer Beleuchtung
- 📊 Übersichtliches UI mit mehreren Panels:
  - **Spielfeld** (Mitte): Hauptansicht mit ASCII-Grafik
  - **Questlog** (Links): Aktuelle Quests
  - **Inventar** (Rechts): Items und Spieler-Stats
  - **Minimap** (Oben rechts): Übersichtskarte
  - **Kampflog** (Unten): Ereignisse und Kampfnachrichten

## Installation & Ausführung

### Voraussetzungen

- Rust (aktuelle stabile Version)
- Cargo

### Build

```bash
cd erebor
cargo build --release
```

### Ausführen

```bash
cd erebor
cargo run --release
```

## Steuerung

### Hauptmenü / Pause-Menü

- `W` / `↑` - Menü nach oben
- `S` / `↓` - Menü nach unten
- `Enter` - Option auswählen
- `ESC` - Zurück / Fortsetzen (im Pause-Menü)

### Bewegung (WASD)

- `W` - Nach oben
- `A` - Nach links
- `S` - Nach unten
- `D` - Nach rechts
- `Q` - Diagonal links-oben
- `E` - Diagonal rechts-oben
- `Z` - Diagonal links-unten
- `C` - Diagonal rechts-unten

### Kampf

- Bewege dich auf ein Monster zu, um es anzugreifen

### Sonstiges

- `.` oder `Leertaste` - Warten (Runde überspringen)
- `ESC` - Pause-Menü öffnen

## Spielmechanik

- **Rundenbasiert**: Jede Aktion kostet eine Runde
- **Sichtfeld**: Du siehst nur Bereiche in deinem Sichtfeld (8 Tiles Radius)
- **Erkundetes Gelände**: Bereits besuchte Bereiche bleiben auf der Karte sichtbar (grau)
- **Monster-KI**: Monster bewegen sich auf dich zu, wenn sie dich sehen können
- **Kampf**: Schadensberechnung basiert auf Angriffs- und Verteidigungswerten

## Symbole

- `@` - Spieler (Grün)
- `g` - Goblin (Rot)
- `o` - Ork (Rot)
- `T` - Troll (Rot)
- `#` - Wand
- `.` - Boden
- `+` - Tür

## Entwicklung

### Engine-Bibliothek testen

```bash
cd erebor-engine
cargo test
```

### Code-Struktur

**erebor-engine/src:**
- `entity.rs` - Entitäten-Definitionen
- `map.rs` - Kartengenerierung und -verwaltung
- `combat.rs` - Kampfsystem
- `turn.rs` - Rundenverwaltung
- `fov.rs` - Field of View Berechnung
- `position.rs` - Positions-Utilities
- `input.rs` - Input-Handling und Action-System
- `ui.rs` - UI-Rendering mit ratatui (inkl. Menüs)
- `game.rs` - Spiellogik und State-Management
- `menu.rs` - Menü-System (States, Items, Navigation)

**erebor/src:**
- `main.rs` - Einstiegspunkt mit thematischen Anpassungen (Logo, Menütexte)

## Lizenz

Siehe LICENSE-Dateien in den jeweiligen Projektordnern.
