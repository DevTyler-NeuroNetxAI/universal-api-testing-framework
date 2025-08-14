#!/bin/bash
set -e

echo "Starting deployment..."

# Build the application
cargo build --release

# Run database migrations
sqlx migrate run

# Start the application
exec ./target/release/server
