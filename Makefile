.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1351 demo
serve: build
	./bin/ara1351 serve
grafico: build
	./bin/ara1351 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1351 grafico /tmp/ara1351-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1351-grafico-check.svg
	./bin/ara1351 demo > /dev/null
	./bin/ara1351 script exemplo/roteiro.json > /dev/null
clean:
	cargo clean
