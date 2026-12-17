.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1051 demo
serve: build
	./bin/ara1051 serve
grafico: build
	./bin/ara1051 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1051 grafico /tmp/ara1051-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1051-grafico-check.svg
	./bin/ara1051 demo > /dev/null
	./bin/ara1051 guide exemplo/itens.json > /dev/null
clean:
	cargo clean
