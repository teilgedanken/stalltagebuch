# Copilot Projekt-Instruktionen (stalltagebuch)

Ziel: Native Android-App und persönliche Linux-Desktop-App mit Dioxus 0.8.0-alpha.4 zur Verwaltung von Wachteln, Ereignissen & Eierproduktion in SpacetimeDB + Nextcloud-WebDAV-Sync für Fotos und Datenbank-Backups. Android bleibt voll unterstützt; Linux nutzt Datei-Auswahl statt Kamera. Fokus auf klare Architektur und Wartbarkeit.

## Architektur & Muster
- Navigation: Enum `Screen` in `src/main.rs`, Wechsel über `Signal<Screen>` und Props `on_navigate: Fn(Screen)` in Komponenten.
- UI Komponenten: In `src/components/*`; jede Screen-Komponente akzeptiert eigene Props + einen `on_navigate` Callback. Keine veralteten APIs (`cx`, `Scope`, `use_state`); benutze `use_signal`, `use_memo`, `use_effect`.
- SpacetimeDB-first: CRUD fuer Quails/Events/EggRecords ueber generated bindings in `src/spacetime_module_bindings/*` und Re-Exports in `src/spacetime/*` (`use_table_*`, `use_reducer_*`, `use_subscription`).
- Services: `src/services/*` fuer lokale Hilfslogik (Fotoverwaltung,  Export/Import). Keine neuen SQLite-CRUD Pfade fuer Quails/Events/EggRecords einfuehren.
- Modelle: `src/models/*` als reine Datenstrukturen (Owned Types, `PartialEq`, `Clone` wenn als Props genutzt).
- Datenbank: Schema + Migration in `database/schema.rs`
- Sync: Settings via `sync_settings` Tabelle; Autostart in `App` über `use_effect` nach `init_database`.
- Plattformgrenzen: Android-Kamera und -Galerie über `camera.rs` + `android/MainActivity.kt`; nutze ClassLoader-Helper (siehe `camera.rs`). Führe keinen direkten Zugriff auf Android APIs außerhalb dieser Brücke ein. Linux-Bildauswahl liegt im `photo-gallery::picker`-Adapter und nutzt den Desktop-Dateidialog.
- Foto-Speicher: unter Linux Originale in `$XDG_DATA_HOME/stalltagebuch/photos` (Standard `~/.local/share/stalltagebuch/photos`), Einstellungen in `$XDG_CONFIG_HOME/stalltagebuch`; Android-Pfade und JNI-Flows nicht verändern.

## Build & Workflow
- Android-Validierung: nutze `./build_android.sh --release`; das Script patcht Gradle, kopiert Manifest/Activity/Res und setzt Java 17. The User will do Android Emulator testing.
- Linux-Desktop lokal starten: `./run_linux.sh`. Es setzt Host-Target und `desktop`-Feature explizit, ohne den Android-Default in `.cargo/config.toml` zu ändern.
- Nutze NIE `dx build`;
- Nutze NIE `cargo check`;
- Nutze NIE `cargo test` - in fact as there are no tests implemented do not run any form of unit tests;
- do NOT wrap to commands into additional bash or similar shells; just execute them directly!
- Installiere APK danach mit: `adb install -r target/dx/stalltagebuch/debug/android/app/app/build/outputs/apk/debug/app-debug.apk`
- Logcat Filter: `adb logcat | grep -iE "stalltagebuch|MainActivity"`

## Internationalisierung
- Keys generieren: `dx-i18n -o locales/de-DE.ftl` (nicht manuell neue Keys direkt in Datei hinzufügen – nur Übersetzungen ergänzen). Nutze vorhandene i18n Initialisierung: `use_init_i18n(i18n::init_i18n);`.
- nutze `tid!` Makro für i18n Keys in Komponenten, z.B. `tid!("home_screen_title")`.

## Stil & Konventionen
- Fehler: Zentral in `error.rs` erweitern statt ad-hoc `eprintln!` Streuung – vorhandene Pattern respektieren.
- Neue Datenbankfelder: Achte auf passende Indexe + `updated_at` Trigger wenn notwendig.

## Beispiele
```rust
let mut current_screen = use_signal(|| Screen::Home);
NavigationBar { current_screen: current_screen(), on_navigate: move |s| current_screen.set(s) }
```
```rust
// Spacetime Table im Screen
let quails = spacetime::use_table_quails();
```

## Prüfliste für neue Features
1. Datenmodell erweitern (models + Migration)
2. Spacetime reducer/table anpassen bzw. verwenden (CRUD/Analyse)
3. UI Screen + Navigation Callback
4. i18n Key erzeugen & Übersetzung nachziehen
5. Android-spezifisch? → Anpassung nur über bestehende JNI-Brücke
6. format code: `cargo fmt`
7. Android-Build mit Script; Linux-Änderungen zusätzlich mit `./run_linux.sh` validieren. Android auf Emulator testen lassen.
8. Check if changes affect this file or other instruction files and update `./.github/copilot-instructions.md` accordingly
