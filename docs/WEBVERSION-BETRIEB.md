# Webversion auf dem eigenen Server betreiben

VivaPlan läuft auch im Browser (#498). Diese Anleitung zeigt, wie Sie die Seite mit Docker Compose auf einem eigenen
Server betreiben, zum Beispiel auf einem NAS oder Mini-PC (#501).

Der Server liefert nur Dateien aus. Gerechnet wird im Browser; Planungen, Eingaben und Ergebnisse verlassen Ihr Gerät
nicht. Der Container speichert nichts und führt kein Zugriffsprotokoll.

**Gedacht für das Heimnetz.** Die Seite hat keine Anmeldung. Richten Sie im Router keine Portweiterleitung auf den Server
ein. Von unterwegs erreichen Sie die Seite über ein VPN ins Heimnetz.

## Voraussetzungen

- Docker mit Docker Compose 2, Prozessor amd64 oder arm64
- für Tablet, Smartphone und andere Rechner: ein eigener Name für VivaPlan und HTTPS (siehe unten)

## Starten

1. Laden Sie `compose.yaml` aus dem [Release](https://github.com/ingen63/VivaPlan/releases) in einen leeren Ordner auf
   dem Server. Releases bis 1.0.0 enthalten diese Datei noch nicht.
2. Starten Sie in diesem Ordner:

   ```sh
   docker compose up -d
   ```

3. Prüfen Sie den Zustand. Nach höchstens 30 Sekunden steht dort `healthy`:

   ```sh
   docker compose ps
   ```

Auf dem Server selbst öffnet `http://127.0.0.1:8080` die Seite. Von anderen Geräten ist sie so noch nicht erreichbar; das
ist die Vorgabe. Ist der Port 8080 belegt, ändern Sie in `compose.yaml` die Zahl in der Mitte, zum Beispiel
`"127.0.0.1:8090:8080"`.

## Im Heimnetz: HTTPS hinter einem Reverse Proxy

Ein Reverse Proxy nimmt die Verbindungen aus dem Heimnetz mit HTTPS an und reicht sie an VivaPlan weiter. Viele NAS haben
einen eingebaut. Er muss auf demselben Server laufen, weil `compose.yaml` den Port nur dort öffnet.

- **Eigener Name, kein Unterpfad:** Geben Sie VivaPlan einen eigenen Namen, zum Beispiel `vivaplan.example.org`, und nicht
  `example.org/vivaplan` neben anderen Anwendungen. «Alle Daten in diesem Browser löschen» leert alles, was unter
  dieser Webadresse gespeichert ist, sonst auch die Daten der anderen Anwendungen.
- **HTTPS:** Nur mit HTTPS kann «Speichern» in Chrome und Edge in dieselbe Datei schreiben. Ohne HTTPS lädt der Browser die
  Datei jedes Mal herunter. Auch der Betrieb ohne Netz, das Ablegen auf dem Startbildschirm als App und die Meldung neuer
  Versionen brauchen HTTPS (#502).
- **Zertifikat:** Der Browser muss dem Zertifikat vertrauen. Für einen Namen einer eigenen Domain stellt Let's Encrypt
  eines aus, mit der DNS-Prüfung auch ohne Zugang aus dem Internet.
- **Kopfzeilen:** Der Proxy darf `Content-Security-Policy`, `Cache-Control` und `ETag` nicht ändern und die Seite nicht
  zwischenspeichern. Er darf auch den Inhalt der Dateien nicht verändern (zum Beispiel verkleinern oder ergänzen): Der
  Browser prüft jede Datei, bevor er sie für den Betrieb ohne Netz ablegt.
- **Protokoll:** VivaPlan führt keines, der Proxy je nach Einstellung schon.

Beispiel für [Caddy](https://caddyserver.com), direkt auf dem Server installiert (`Caddyfile`), mit eigenem Zertifikat:

```caddyfile
vivaplan.example.org {
	tls /etc/caddy/vivaplan.crt /etc/caddy/vivaplan.key
	reverse_proxy 127.0.0.1:8080
}
```

Beispiel für nginx:

```nginx
server {
    listen 443 ssl;
    server_name vivaplan.example.org;
    ssl_certificate     /etc/nginx/vivaplan.crt;
    ssl_certificate_key /etc/nginx/vivaplan.key;
    location / { proxy_pass http://127.0.0.1:8080; }
}
```

Läuft der Proxy selbst in einem Container, erreicht er `127.0.0.1` des Servers nicht. Verbinden Sie dann beide Container
über ein gemeinsames Docker-Netz, entfernen Sie `ports` und verwenden Sie als Ziel `http://web:8080`.

**Ohne Proxy** geht es mit `"8080:8080"` statt `"127.0.0.1:8080:8080"`. Die Seite ist dann für alle Geräte im Netz ohne
HTTPS erreichbar: «Speichern» ist ein Download, und wer im Netz mitliest oder eingreift, kann die Seite verändern. Docker
umgeht mit dieser Einstellung ausserdem die Regeln mancher Firewalls (zum Beispiel `ufw`).

## Aktualisieren

1. Laden Sie `compose.yaml` des neuen Release, oder ändern Sie die Version in der Zeile `image:`. Eigene Änderungen, zum
   Beispiel am Port, müssen Sie übernehmen.
2. Starten Sie im selben Ordner:

   ```sh
   docker compose up -d
   ```

**Mit HTTPS** meldet VivaPlan die neue Version beim nächsten Laden der Seite, in einem offenen Tab spätestens, wenn Sie ihn
nach mehr als einer Stunde wieder nach vorne holen. Der Browser arbeitet mit der alten weiter, bis der Nutzer «Neue Version
laden» wählt. Die Planung bleibt dabei erhalten.

**Ohne HTTPS** erhält der Browser die neue Version beim nächsten Laden. Ein offener Tab arbeitet mit der alten weiter, bis Sie
ihn neu laden; speichern Sie vorher.

Zurück zur alten Version geht es auf demselben Weg. Ändern Sie die Dateien der Seite nicht von Hand: Browser mit HTTPS
übernehmen nur vollständige Versionen, wie `make web` sie baut.

Die Version ist fest eingetragen, damit sich nichts ohne Ihr Zutun ändert. Aktualisieren Sie bei jeder neuen Version: Sie
bringt auch Korrekturen für den Webserver im Container.

Beenden und entfernen: `docker compose down`. Auf dem Server bleiben keine Daten zurück.

## Prüfen, woher Image und Dateien stammen

Mit der [Kommandozeile von GitHub](https://cli.github.com), Version einsetzen:

```sh
gh attestation verify oci://ghcr.io/ingen63/vivaplan-web:<Version> --repo ingen63/VivaPlan
gh attestation verify vivaplan-web-<Version>.tar.gz --repo ingen63/VivaPlan
sha256sum -c vivaplan-web-<Version>-SHA256SUMS
```

`vivaplan-web-<Version>.spdx.json` nennt die Bibliotheken im Rechenkern. Die Liste der Pakete im Image (Alpine, nginx)
hängt am Image: `docker buildx imagetools inspect ghcr.io/ingen63/vivaplan-web:<Version> --format '{{ json .SBOM }}'`.

## Ohne Container

`vivaplan-web-<Version>.tar.gz` enthält dieselben Dateien für einen beliebigen Webserver, ebenfalls unter einem eigenen
Namen. Der Webserver sollte dieselben Kopfzeilen senden wie
[`nginx.conf`](../crates/web/container/nginx.conf). Wichtig ist `Cache-Control: no-cache`; sonst mischt der Browser nach einem
Update alte und neue Dateien.

## Was der Container darf

| Einstellung in `compose.yaml` | Wirkung |
|---|---|
| Benutzer 101 (im Image) | läuft ohne Root |
| `read_only`, `tmpfs: /tmp` | Dateisystem schreibgeschützt; nur `/tmp` im Arbeitsspeicher ist beschreibbar |
| `cap_drop: ALL`, `no-new-privileges` | keine Zusatzrechte, auch später nicht |
| kein Volume | der Container kann nichts dauerhaft speichern |
| `127.0.0.1:8080` | nur auf dem Server selbst erreichbar |
| `healthcheck` | prüft alle 10 Sekunden, ob die Seite antwortet |
