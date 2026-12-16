# ARA 885 — Projeção Mapeada
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara885 demo

serve: build
	./bin/ara885 serve

grafico: build
	./bin/ara885 grafico assets/grafico.svg

assets: build
	python3 tools/make_assets.py

check: test build
	./bin/ara885 demo > /dev/null
	./bin/ara885 projetar exemplo/projeto.json > /dev/null
	./bin/ara885 grafico /tmp/grafico-885.svg
	diff assets/grafico.svg /tmp/grafico-885.svg

clean:
	cargo clean
