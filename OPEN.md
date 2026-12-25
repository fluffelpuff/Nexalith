# Offene Nexa-Anbindungen und Plattformentscheidungen

Diese Punkte bleiben bewusst ohne Ersatzimplementierung im Plattformcode.

## mTLS und Linux-API-NSI

Im geprüften Nexa-Quellstand
`Nexa_Source_1.0.0_Phase13_NBP_Ungetestet` bietet `std/tls` die Funktionen
`Connect`, `Send`, `Receive`, `Close`, `LocalAddress` und `RemoteAddress`.
Der native Provider in `src/bin/network_host.rs:430` verwendet die eingebauten
öffentlichen Trust Roots und `with_no_client_auth()`. Listener, Accept,
Client-Zertifikatkonfiguration und Abfrage einer authentifizierten
Peer-Zertifikatsidentität werden über diesen Vertrag noch nicht angeboten.

Nexalith wartet auf die entsprechenden Nexa-Funktionen. Danach können tatsächliche
Verbindungen, Zertifikatzuordnung, Trust-Konfiguration und Zertifikatwechsel
angeschlossen werden. Der lokale Peer-Katalog wird dadurch nicht automatisch zu
einem Verzeichnis authentifizierter Cluster-Mitglieder.

Für die allgemeine Linux-API-NSI sind noch der konkrete Funktionskatalog,
Signaturen und Grants erforderlich. Es wurden keine fiktiven NSI-IDs oder
Linux-Funktionsdeklarationen eingeführt. Linux-Sockets allein stellen noch keine
TLS-Implementierung bereit.

## Datenbank

Im geprüften Quellbaum wurde kein fertiger Datenbanktreiber gefunden.
Die vorhandenen Dateizugriffe und der neue lokale Artefaktkatalog sind keine
Datenbank. Noch offen bleiben insbesondere Datenbankprodukt, Anbindung,
Fehlerdarstellung, Transaktionen, Schema und Wiederanlaufverhalten.

## Nexa-Binarys prüfen und intern ausführen

Nexas Rust-Laufzeit enthält den NXBF-Decoder, Verifier und Linker.
`LoadLib` und `ResolveFromLib` dienen dynamischen `.nxdynlb`-Bibliotheken in der
laufenden VM; sie sind keine Ausführung weiterer `.nxb`-Anwendungen mit
eigenständigem Ausführungskontext.

Benötigt wird eine reguläre Nexa-Schnittstelle, über die ein laufendes NX++-Programm
weitere Binarys prüfen und intern ausführen sowie Ergebnisse und Fehler erhalten
kann. Diese Anbindung bleibt offen. Es gibt keinen externen VM-Prozess als
Zwischenlösung und keine nachgebaute VM oder Binary-Verifikation in NX++.

Vor der Integration sind außerdem Einstiegspunkte, Abbruch, Ressourcenbudgets,
zulässige Host-/NSI-Zugriffe und die Form der Ergebnisse zu klären. Die vorhandene
SHA-256-Kennung identifiziert eingelesene Inhalte; sie entscheidet nicht über deren
Zulässigkeit oder Isolation.

## Plattformregeln

Nicht festgelegt sind Cluster-Mitgliedschaft und Node-Ausfälle, Nachrichtenformat
und Zustellung, Contract-Zustand und Änderungen daran, Zuständigkeiten und
Replikation sowie Isolation. Deshalb enthält der Code bislang keine Leader-Wahl,
Quoren, Replikationsregeln, Blockchain, Konsens oder Contract-Commit-Logik.

## Prüfung dieses Grundgerüsts

Die NX++-Tests prüfen die tatsächlich implementierte Konfiguration,
Zustandsgrenzen, Peer-Adressen, Artefaktdeduplizierung und Größenlimits,
Dateiaufnahme sowie die Anzeige der offenen Integrationen. Sie sind keine
Qualifizierung für einen laufenden mTLS-Cluster oder für Contract-Ausführung.
