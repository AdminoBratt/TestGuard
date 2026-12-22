.PHONY: all test lint docs

all: lint test

test:
	python -m pytest

lint:
	ruff check src

docs:
	sphinx-build docs out

serve:
	python -m http.server
