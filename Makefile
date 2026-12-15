# ARA 524 — Carreira
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara524 demo

serve: build
	./bin/ara524 serve

grafico: build
	./bin/ara524 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara524 grafico /tmp/grafico-524.svg
	diff assets/grafico.svg /tmp/grafico-524.svg

clean:
	cargo clean
