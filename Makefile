.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1147 demo
serve: build
	./bin/ara1147 serve
grafico: build
	./bin/ara1147 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1147 grafico /tmp/ara1147-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1147-grafico-check.svg
	./bin/ara1147 demo > /dev/null
	./bin/ara1147 analyze exemplo/diario.json > /dev/null
clean:
	cargo clean
