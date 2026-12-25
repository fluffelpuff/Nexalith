# Nexalith

Die lokale Grundlage der geplanten Nexa-Contract-Plattform, implementiert in **NX++**.
Der Code liegt in `src/`. Die allgemeine Linux-API-NSI bleibt die vorgesehene native
Systemanbindung. Ihre konkreten Funktionen werden erst eingebunden, wenn Nexa sie
bereitstellt.

## Bereits implementiert

- Typisierte Node-Konfiguration, JSON-Dekodierung und Prüfung der lokalen Grenzen.
- Einmalige Vorbereitung einer Node; eine ungültige Konfiguration verändert den Zustand nicht.
- Lokales Verzeichnis konfigurierter Peer-Adressen mit Prüfung von IDs, Ports,
  Duplikaten und Kapazität sowie Lesen und Entfernen von Einträgen.
- Einlesen von Artefaktdateien über Nexas vorhandene Dateifunktionen.
- Ein Katalog für **ungeprüfte Artefaktkandidaten im Arbeitsspeicher** mit SHA-256,
  Deduplizierung, Einzelgrößen-, Anzahl- und Gesamtnutzdatenlimit sowie Entfernen
  und Abrufen der eingelesenen Bytes.
- Ein JSON-Status, der lokale Vorbereitung und Plattformbereitschaft getrennt ausweist.

Diese Grenzen sind lokale Konfiguration des Grundgerüsts. Die Standardwerte aus
`DefaultNodeConfig` sind 128 Peer-Adressen, 64 Artefakte, 16 MiB je Artefakt und
64 MiB gesamte Artefaktnutzdaten. Sie begrenzen weder den tatsächlichen Speicher
der VM noch die beim Kopieren und Hashen zeitweise benötigten zusätzlichen Bytes.
`examples/node.json` enthält eine passende Konfiguration.

Der Peer-Katalog beschreibt Adressen. Authentifizierung, Erreichbarkeit und
Cluster-Mitgliedschaft werden daraus nicht abgeleitet. Die Node-ID ist vorerst
eine lokale Konfigurationsangabe und wird noch nicht an ein Zertifikat gebunden.

## Offene Integrationen

| Bereich | Aktueller Stand |
| --- | --- |
| mTLS | Offen, bis Nexa die benötigten Client- und Serverfunktionen einschließlich Zertifikaten bereitstellt. |
| Linux-API-NSI | Allgemeine NSI vorgesehen; im freigegebenen Quellbaum wurde noch kein fertiger Linux-API-Provider gefunden. |
| Datenbank | Offen; Datenbanktyp, Treiber und Transaktionszugriffe sind noch nicht festgelegt. |
| Binary-Prüfung | Nexas Verifier existiert in der Laufzeit. Eine passende aufrufbare NX++-Schnittstelle für weitere Anwendungsbinarys fehlt noch. |
| Interne Binary-Ausführung | Offen, bis Nexa die dafür vorgesehene Schnittstelle liefert. |
| Clustering, Kommunikation, Contract-Zustand und Isolation | Regeln und spätere Umsetzung bleiben offen. |

Es gibt keinen Start externer VMs, keinen `std/process`-Aufruf und keine
Nexalith-spezifische NSI. Nested VMs, Protection Rings und ScriptVMs sind keine
Voraussetzung für die vorhandenen Module. Eine Blockchain oder ein
Konsensmechanismus ist nicht festgelegt.

`StageArtifact` und `StageArtifactFile` speichern Bytes als Kandidaten. Auch eine
Datei mit der Endung `.nxb` und einem berechneten Hash hat damit weder die
NXBF-Verifikation noch eine Herkunftsprüfung oder eine Ausführungsfreigabe
erhalten. Die Plattform meldet bis zur tatsächlichen Integration
`operational: false`.

## Quellstruktur

| Datei | Aufgabe |
| --- | --- |
| `src/Config.nxpp` | Konfiguration, Standardwerte, JSON und Validierung |
| `src/Node.nxpp` | Lokaler Vorbereitungszustand |
| `src/Peers.nxpp` | Konfigurierte Peer-Adressen |
| `src/Artifacts.nxpp` | Begrenzter Katalog ungeprüfter Bytes |
| `src/ArtifactFiles.nxpp` | Dateizugriff für die Aufnahme von Kandidaten |
| `src/Status.nxpp` | Status und Liste der offenen Integrationen |
| `src/Main.nxpp` | Gibt den aktuellen Grundlagenstatus als JSON aus |
| `tests/Core.nxpp` | Verhaltenstests in NX++ |
| `tools/check.py`, `tools/checker.rs` | Entwicklungswerkzeuge für Compiler, Verifier und Tests |

Die Exportfunktionen sind innerhalb eines laufenden Nexalith-Programms nutzbar.
`PrepareNode` beziehungsweise `PrepareNodeJson` bereitet die lokale Konfiguration
vor; anschließend können Peer-Adressen und Artefaktkandidaten verwaltet werden.
`Main` gibt aktuell den Status aus und beendet sich. Ein Netzwerkdienst oder eine
Contract-Ausführung wird noch nicht gestartet. Der lokale Zustand bleibt nur für
die Lebensdauer der laufenden Programminstanz erhalten.

## Bauen und prüfen

Mit dem Nexa-Compiler aus demselben Quellstand:

```sh
nexac build .
nexac verify build/nexalith.nxb
```

Die vollständige lokale Prüfung kann auch direkt mit dem freigegebenen Quellbaum
erfolgen. Dafür werden Python 3, Cargo, die Nexa-Rust-Toolchain und die bereits
vorhandenen Cargo-Abhängigkeiten benötigt:

```sh
python3 tools/check.py --nexa-source /pfad/zum/Nexa-Quellstand
```

Mit `--format` wird zuvor Nexas eigener Formatter auf die NX++-Dateien angewendet.
Alternativ kann `NEXA_SOURCE` den Quellpfad angeben. `--target-dir` wählt das
Cargo-Buildverzeichnis; standardmäßig liegt es im temporären Verzeichnis.

Das Prüfwerkzeug kompiliert das Plattformprogramm, prüft das erzeugte NXBF und
führt die NX++-Tests in der eingebetteten Nexa-VM aus. Es startet keine externe
`nxvm`. Der Rust-Code ist ausschließlich ein Entwicklungswerkzeug. Er implementiert
keine Plattformlogik und wird nicht in `build/nexalith.nxb` aufgenommen. Die
Testfunktionen werden ebenfalls nicht in das Plattformbinary aufgenommen.

Geprüft gegen `Nexa_Source_1.0.0_Phase13_NBP_Ungetestet`: **23 NX++-Tests
bestanden**, regulärer Projektbau mit `nexac build` erfolgreich und das erzeugte
`build/nexalith.nxb` mit `nexac verify` geprüft. Die Prüfung erfolgte lokal auf
macOS; die offenen Linux-, Netzwerk- und Ausführungsschnittstellen sind damit
noch nicht qualifiziert.

Nexas derzeitige Dateifunktionen können bei Provider- oder Berechtigungsfehlern
die Ausführung abbrechen. Die zusätzlichen Prüfungen in `StageArtifactFile`
liefern für fehlende, leere oder zu große Dateien eigene Fehler, ersetzen aber
keine noch fehlende allgemeine Schnittstelle für behandelbare I/O-Fehler.
Einlesen erfolgt begrenzt auf die zuvor ermittelte Größe; ein gleichermaßen großer
Dateiinhalt kann sich währenddessen ändern. Gespeichert und gehasht werden die
tatsächlich gelesenen Bytes, ohne Zusage einer atomaren Dateiversion.
