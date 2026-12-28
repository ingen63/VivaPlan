.PHONY: test test-quiet ui-unit clippy coverage coverage-diff mutants mutants-diff proptest fuzz quality report network-free wasm web web-image web-image-test web-image-oci english ui-texts golden-numbers i18n-table i18n-check icons changelog test-blocks reference-run dev-agents-config mutants-excludes deny
test:        ; cargo nextest run --workspace
# #160: dieselben Tests, aber nur Fehlschläge, langsame Tests und die Zusammenfassung (für Claude Code: wenig Kontext)
QUIET = --status-level fail --final-status-level slow --hide-progress-bar --cargo-quiet
# #165: die Sprachprüfung läuft mit, sobald die Übergangsliste in tools/check_english.py leer ist (--gate)
# #170: keine deutschen Oberflächentexte ausserhalb der Texttabelle
# #180: Prüfung der Übersetzungen gegen das Deutsche (Längenhinweise nur in make i18n-check)
# #188: Release Notes in vier Sprachen gegen CHANGELOG.md, samt Tests des Skripts
# #63: Tests des Werkzeugs für die Steuerdatei (tools/steuerdaten)
# #316: keine eingebetteten Testblöcke über 100 Zeilen in crates/*/src (Ausnahmen in tools/check_test_blocks.py)
test-quiet:  ; cargo nextest run --workspace $(QUIET) && ./tools/check-english.sh --gate && python3 tools/check_ui_texts.py && python3 tools/check_i18n.py && python3 -m unittest -q tools/test_icons.py tools/test_changelog.py tools/test_mcpb.py tools/test_update_manifest.py tools/test_web_image.py tools/test_web_offline.py tools/test_check_test_blocks.py tools/test_git_hooks.py tools/test_ki_durchsicht.py tools/test_ki_durchsicht_lauf.py tools/test_check_mutants_excludes.py && python3 tools/check_mutants_excludes.py && python3 tools/changelog.py check && python3 -I -m unittest discover -q -s tools/steuerdaten && python3 tools/check_test_blocks.py && $(MAKE) -s dev-agents-config
# #316/AK5: Unit-Tests in <modul>/tests.rs statt eingebettet; meldet Testblöcke über 100 Zeilen, samt Tests des Skripts
test-blocks: ; python3 -m unittest discover -s tools -p 'test_check_test_blocks.py' && python3 tools/check_test_blocks.py
# #316/AK2: Referenzrechnung (Beispielplanung, Bootstrap, Seed 42, 50'000 Läufe): Median über 5 Läufe, Spitzenspeicher
reference-run:; python3 tools/reference_run.py
# #87: reine Hilfsfunktionen der Oberfläche (crates/app/ui/util.js), ohne Browser
# #147: runs.test.js braucht fake-indexeddb (e2e/node_modules)
ui-unit:     ; [ -d e2e/node_modules/fake-indexeddb ] || (cd e2e && npm ci); node --test e2e/unit/*.test.js
# #157: keine Netzwerk-Bibliothek in den Abhängigkeiten (cargo tree, Sperrliste), samt Tests des Skripts
network-free:; python3 -m unittest discover -s tools -p 'test_check_network_free.py' && ./tools/check-network-free.sh
# #496: Rechenkern als WebAssembly-Modul (crates/web) bauen, prüfen und in Node gegen den nativen Rechenkern und die
# Golden-Dateien rechnen lassen; braucht `rustup target add wasm32-unknown-unknown` und Node
WASM = --target wasm32-unknown-unknown
wasm:        ; cargo clippy -p vivaplan-web $(WASM) -- -D warnings && cargo clippy -p vivaplan-engine --lib --no-default-features $(WASM) -- -D warnings && cargo clippy -p vivaplan-engine --test wasm -- -D warnings && cargo build --release -p vivaplan-web $(WASM) && cargo nextest run -p vivaplan-engine --test wasm -E 'test(/^issue_(49[678]|503)_/)'
# #498: Webseite als Ordner mit statischen Dateien (Vorgabe target/web; anderer Ordner: make web WEB=<Ordner>)
WEB ?=
web:         ; ./tools/build-web.sh $(WEB)
# #501: Container der Webversion (braucht Docker mit buildx): Seite bauen, Release-Dateien nach target/web-image, Image mit
# dem Namen aus compose.yaml. --no-cache: holt die neusten Korrekturen von Alpine. web-image-test prüft das gebaute Image;
# web-image-oci legt es für eine Plattform als OCI-Archiv ab (Vorgabe amd64 nach local/web-image)
WEB_IMAGE = docker buildx build --no-cache --build-context container=crates/web/container -f crates/web/container/Dockerfile
PLATFORM ?= linux/amd64
OCI ?= local/web-image
web-image:   ; ./tools/build-web.sh && python3 tools/web_image.py pack && $(WEB_IMAGE) --load -t $$(python3 tools/web_image.py name) target/web
web-image-test:; python3 -m unittest -q tools/test_web_image.py tools/test_web_offline.py && cd e2e && npx playwright test -c web-image.config.js
web-image-oci:
	./tools/build-web.sh && python3 tools/web_image.py pack && mkdir -p $(OCI)
	name=$$(python3 tools/web_image.py name); file=vivaplan-web-$${name##*:}-$$(basename $(PLATFORM)).oci.tar; \
	  $(WEB_IMAGE) --platform $(PLATFORM) --provenance=false --output type=oci,dest=$(OCI)/$$file,name=$$name target/web && \
	  cd $(OCI) && shasum -a 256 $$file | tee $$file.sha256
# #457: bekannte Sicherheitslücken und Lizenzen der Abhängigkeiten (cargo-deny, deny.toml; lädt die Datenbank von RustSec)
deny:        ; cargo deny --locked check && cargo deny --locked --manifest-path fuzz/Cargo.toml --config deny.toml check advisories sources
# #165: deutsche Kommentare und Testnamen (ohne Pfade der Übergangsliste), samt Tests des Skripts
english:     ; python3 -m unittest discover -s tools -p 'test_check_english.py' && ./tools/check-english.sh
# #170: deutsche Oberflächentexte ausserhalb der Texttabelle (crates/app/ui/i18n/de.json), samt Tests des Skripts
ui-texts:    ; python3 -m unittest discover -s tools -p 'test_check_ui_texts.py' && python3 tools/check_ui_texts.py
# #180: Übersetzungen (Glossarbegriffe, Platzhalter und Zahlen, Reste, Aufbau der Hilfe, Anrede, Länge) gegen das
# Deutsche; Ausnahmen in tools/i18n_check_exceptions.json, samt Tests des Skripts
i18n-check:  ; python3 -m unittest discover -s tools -p 'test_check_i18n.py' && python3 tools/check_i18n.py --hints
# #182/AK1: gemeinsame Prüftabelle der Übersetzungen (local/i18n-review/tabelle.csv), samt Tests des Skripts
i18n-table:  ; python3 -m unittest discover -s tools -p 'test_i18n_review_table.py' && python3 tools/i18n_review_table.py
# #176/AK2: Golden-Dateien gegenüber BASE (Vorgabe HEAD) ohne Textfelder vergleichen, samt Tests des Skripts
golden-numbers:; python3 -m unittest discover -s tools -p 'test_golden_numbers.py' && python3 tools/golden_numbers.py --base $${BASE:-HEAD}
# #188: Release Notes (CHANGELOG*.md) gegen das Deutsche; Text des Release einer Version: python3 tools/changelog.py notes v1.2.3
changelog:   ; python3 -m unittest discover -s tools -p 'test_changelog.py' && python3 tools/changelog.py check
# #185: App-Icons und Favicon aus crates/app/icons/icon.svg und icon-small.svg, samt Vorschau (macOS)
icons:       ; ./tools/make-icons.sh --preview && python3 -m unittest tools/test_icons.py
# #88: wie im Workflow, Warnungen sind Fehler
clippy:      ; cargo clippy --workspace --all-targets -- -D warnings && cd fuzz && cargo clippy --all-targets -- -D warnings
coverage:    ; cargo llvm-cov nextest --workspace --html --open
# #39: Abdeckung des geänderten Codes gegenüber BASE (Vorgabe origin/main); ein Hinweis, keine Sperre
coverage-diff:
	mkdir -p local/test-quality && cargo llvm-cov nextest --workspace --lcov --output-path local/test-quality/lcov.info
	python3 tools/coverage_diff.py local/test-quality/lcov.info $${BASE:-origin/main}
# #43: 8 parallele Arbeitskopien (10 Kerne); Profil, Zeitgrenze, Testauswahl und Ausgabeordner (local/mutants.out)
# stehen in .cargo/mutants.toml
mutants:     ; cargo mutants --workspace -j 8 --no-shuffle
mutants-diff:; git diff origin/main...HEAD > /tmp/pr.diff && cargo mutants --in-diff /tmp/pr.diff
# #421: Jeder Ausschluss in .cargo/mutants.toml trifft mindestens einen Mutanten (läuft auch in test-quiet)
mutants-excludes:; python3 -m unittest discover -s tools -p 'test_check_mutants_excludes.py' && python3 tools/check_mutants_excludes.py
proptest:    ; PROPTEST_CASES=10000 cargo nextest run --workspace -E 'test(/proptest/)'
fuzz:        ; cd fuzz && for t in $$(cargo +nightly fuzz list); do mkdir -p corpus/$$t; s=; [ -d seeds/$$t ] && s=seeds/$$t; cargo +nightly fuzz run $$t corpus/$$t $$s -- -max_total_time=60; done
quality:     ; ./tools/test-quality.sh
# #41: Übersichtsseite «Testqualität» aus den vorhandenen Ergebnissen (nach make test, coverage und mutants)
report:      ; python3 tools/report/report.py

# Plugin dev-agents (Marktplatz projekte): Konfiguration in .claude/dev-agents/ prüfen; fehlt das Plugin (CI), übersprungen
DEV_AGENTS ?= $(HOME)/Documents/Papa/Projekte/Claude/marketplace/projekte/plugins/dev-agents
dev-agents-config:
	@if [ -d "$(DEV_AGENTS)" ]; then \
	  python3 "$(DEV_AGENTS)/scripts/agent_guard.py" check-config .claude/dev-agents/agent_guard.json && \
	  python3 "$(DEV_AGENTS)/scripts/test_weakening.py" --repo . --check-config; \
	else echo "dev-agents nicht gefunden, Prüfung der Konfiguration übersprungen"; fi
