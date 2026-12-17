.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1383 demo
serve: build
	./bin/ara1383 serve
grafico: build
	./bin/ara1383 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1383 grafico .grafico-check.svg
	diff assets/grafico.svg .grafico-check.svg
	rm -f .grafico-check.svg
	./bin/ara1383 demo > /dev/null
	./bin/ara1383 explore exemplo/rede.json > /dev/null
	./bin/ara1383 --version
clean:
	cargo clean
