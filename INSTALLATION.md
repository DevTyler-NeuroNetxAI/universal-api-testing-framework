# Installation Guide - Universal API Testing Framework

This guide provides detailed installation instructions for Universal API Testing Framework.

## System Requirements

- **OS**: Linux, macOS, or Windows
- **RAM**: 4GB minimum, 8GB recommended
- **Disk Space**: 2GB free space
- **Network**: Internet connection for downloading dependencies

## Prerequisites

### Rust 1.70+
```bash
# Install Rust via rustup (all platforms)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# Verify installation
rustc --version
cargo --version
```

### Additional Tools
```bash
# Install database CLI tools
cargo install sqlx-cli

# Install development tools
cargo install cargo-watch
```

## Installation Steps

### 1. Clone the Repository

```bash
git clone https://github.com/DevTyler-NeuroNetxAI/universal-api-testing-framework.git
cd universal api testing framework
```

### 2. Environment Setup

```bash
# Copy the environment template
cp .env.template .env

# Edit the environment file with your settings
nano .env  # or use your preferred editor
```

### 3. Configure Environment Variables

Edit the `.env` file and set the following required variables:

```bash
# Application
APP_NAME="Your App Name"
ENVIRONMENT=development

# Database
DATABASE_URL=postgresql://username:password@localhost:5432/database_name

# Security
SECRET_KEY=your-secret-key-here
```

### 4. Install Dependencies

```bash
# Dependencies are automatically downloaded and compiled
cargo build
```

### 5. Database Setup

Set up your database according to the technology stack

### 6. Initialize the Application

Start the application using the appropriate commands

### 7. Verify Installation

```bash
# Check application health
curl http://localhost:8000/health

# Expected response:
# {"status": "healthy", "timestamp": "..."}

# Open in browser (if applicable)
open http://localhost:8000
```

## Troubleshooting

### Common Issues

Common installation issues and their solutions

### Getting Help

If you encounter issues:

1. Check the logs for error messages
2. Verify all environment variables are set correctly
3. Ensure all prerequisites are installed
4. Check the [Development Guide](./DEVELOPMENT.md) for additional help
5. Create an issue with detailed error information

## Next Steps

After successful installation:

1. Read the [Development Guide](./DEVELOPMENT.md)
2. Check the [API Documentation](./docs/API.md)
3. Review the [Deployment Guide](./docs/DEPLOYMENT.md)

---

*Auto-generated installation guide. Update as needed.*
