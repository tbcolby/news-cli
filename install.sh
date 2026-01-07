#!/bin/bash

set -e

echo "Installing news-cli..."

# Build release binary
cargo build --release

# Install to cargo bin
cargo install --path .

# Verify installation
if command -v news-cli &> /dev/null; then
    echo "✓ news-cli installed successfully!"
    echo ""
    echo "Quick start:"
    echo "  news-cli fetch          # Fetch latest news"
    echo "  news-cli analyze        # Analyze for bias/propaganda"
    echo "  news-cli digest         # View digest"
    echo ""
    echo "Run 'news-cli --help' for more commands."
else
    echo "✗ Installation failed. Make sure ~/.cargo/bin is in your PATH."
    exit 1
fi
