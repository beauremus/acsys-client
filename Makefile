.PHONY: develop wheel clean deploy all

# Default target, run when you just type `make`
all: develop

# Build and install the library for local development.
# To use: `make` or `make develop`
develop:
	@echo "Building for development..."
	maturin develop

# Build a distributable wheel file in target/wheels.
# To use: `make wheel`
wheel: clean
	@echo "Building distributable wheel..."
	maturin build --release

# This target cleans up build artifacts from both Rust and Python.
# To use: `make clean`
clean:
	@echo "Cleaning project..."
	cargo clean
	@echo "Removing Python cache and build artifacts..."
	find . -type d -name "__pycache__" -exec rm -rf {} +
	find acsys -name "*.so" -delete
	rm -rf dist build acsys.egg-info .eggs target/wheels

# Deploy the distributable wheel to the server.
# To use: `make deploy`
deploy: wheel
	scp target/wheels/* chablis:/usr/local/www/data/pip3/acsys-cli/

