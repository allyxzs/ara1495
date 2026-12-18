.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1495 demo
serve: build
	./bin/ara1495 serve
grafico: build
	./bin/ara1495 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1495 grafico /tmp/ara1495-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1495-grafico-check.svg
	./bin/ara1495 demo > /dev/null
	./bin/ara1495 plan exemplo/modulos.json > /dev/null
clean:
	cargo clean
