# Shortcuts for developers
.PHONY: all test lint docs

all: lint test

test:
	python -m pytest

lint:
	ruff check src examples

docs:
	sphinx-build docs out
