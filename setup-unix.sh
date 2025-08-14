#!/bin/bash
# Universal API Testing Framework - Automated Setup Script for Linux/macOS
# This script will install all prerequisites and set up the project automatically

set -e  # Exit on any error

echo "🚀 Setting up Universal API Testing Framework..."
echo "📋 Detecting system and installing prerequisites..."

# Color codes for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Detect OS
if [[ "$OSTYPE" == "darwin"* ]]; then
    OS="macos"
    print_status "Detected macOS"
elif [[ "$OSTYPE" == "linux-gnu"* ]]; then
    OS="linux"
    print_status "Detected Linux"
    # Detect Linux distribution
    if [ -f /etc/os-release ]; then
        . /etc/os-release
        DISTRO=$ID
    fi
else
    print_error "Unsupported operating system: $OSTYPE"
    exit 1
fi

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Function to install package manager if needed
install_package_manager() {
    if [[ "$OS" == "macos" ]]; then
        if ! command_exists brew; then
            print_status "Installing Homebrew..."
            /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
            echo 'eval "$(/opt/homebrew/bin/brew shellenv)"' >> ~/.zshrc
            eval "$(/opt/homebrew/bin/brew shellenv)"
        fi
    elif [[ "$OS" == "linux" ]]; then
        if [[ "$DISTRO" == "ubuntu" ]] || [[ "$DISTRO" == "debian" ]]; then
            print_status "Updating package list..."
            sudo apt update
        elif [[ "$DISTRO" == "centos" ]] || [[ "$DISTRO" == "rhel" ]] || [[ "$DISTRO" == "fedora" ]]; then
            print_status "Updating package list..."
            if command_exists dnf; then
                sudo dnf update -y
            else
                sudo yum update -y
            fi
        fi
    fi
}

# Install Rust and related tools
install_rust() {
    print_status "Installing Rust 1.70+..."
    
    # Install Rust via rustup
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source ~/.cargo/env
    
    # Install additional tools
    cargo install sqlx-cli cargo-watch
    
    if [[ "$OS" == "macos" ]]; then
        brew install postgresql
        brew services start postgresql
    elif [[ "$OS" == "linux" ]]; then
        if [[ "$DISTRO" == "ubuntu" ]] || [[ "$DISTRO" == "debian" ]]; then
            sudo apt install -y postgresql postgresql-contrib build-essential libpq-dev pkg-config libssl-dev git
            sudo systemctl start postgresql || print_warning "Failed to start PostgreSQL service"
            sudo systemctl enable postgresql || print_warning "Failed to enable PostgreSQL service"
        elif [[ "$DISTRO" == "centos" ]] || [[ "$DISTRO" == "rhel" ]] || [[ "$DISTRO" == "fedora" ]]; then
            if command_exists dnf; then
                sudo dnf install -y postgresql-server postgresql-contrib gcc openssl-devel libpq-devel pkg-config git
            else
                sudo yum install -y postgresql-server postgresql-contrib gcc openssl-devel libpq-devel pkg-config git
            fi
            sudo postgresql-setup initdb || print_warning "Failed to initialize PostgreSQL database"
            sudo systemctl start postgresql || print_warning "Failed to start PostgreSQL service"
            sudo systemctl enable postgresql || print_warning "Failed to enable PostgreSQL service"
        fi
    fi
    
    print_success "Rust installation completed"
}

# Clone repository and setup Rust project
setup_rust_project() {
    print_status "Cloning repository..."
    
    # Clone the repository
    if [ ! -d "universal-api-testing-framework" ]; then
        git clone https://github.com/DevTyler-NeuroNetxAI/universal-api-testing-framework.git universal-api-testing-framework
    else
        print_warning "Directory universal-api-testing-framework already exists, skipping clone"
    fi
    
    # Change to project directory
    cd universal-api-testing-framework
    print_status "Building Rust project..."
    
    # Clean up any existing build artifacts
    if [ -d "target" ]; then
        print_status "Cleaning existing build artifacts..."
        cargo clean
    fi
    
    # Build the project
    if cargo build; then
        print_success "Build completed successfully"
    else
        print_warning "Build failed, but project is set up"
    fi
    
    print_success "Rust project setup completed"
}

# Setup database
setup_database() {
    print_status "Setting up database..."
    
    # Create database
    if [[ "$OS" == "macos" ]]; then
        createdb universal-api-testing-framework_db 2>/dev/null || echo "Database may already exist"
    elif [[ "$OS" == "linux" ]]; then
        sudo -u postgres createdb universal-api-testing-framework_db 2>/dev/null || echo "Database may already exist"
        sudo -u postgres createuser universal-api-testing-framework_user 2>/dev/null || echo "User may already exist"
    fi
    
    print_success "Database setup completed"
}

# Generate environment configuration
setup_environment() {
    print_status "Setting up environment configuration..."
    
    if [ ! -f ".env" ]; then
        if [ -f ".env.template" ]; then
            cp .env.template .env
            print_success "Environment file created from template"
            print_warning "Please edit .env file with your specific configuration"
        elif [ -f ".env.example" ]; then
            cp .env.example .env
            print_success "Environment file created from example"
            print_warning "Please edit .env file with your specific configuration"
        fi
        
        # Update database URL if needed
        if [[ "$OS" == "linux" ]]; then
            sed -i "s/username:password@localhost/universal-api-testing-framework_user:password@localhost/g" .env 2>/dev/null || true
            sed -i "s/database_name/universal-api-testing-framework_db/g" .env 2>/dev/null || true
        else
            sed -i '' "s/database_name/universal-api-testing-framework_db/g" .env 2>/dev/null || true
        fi
    else
        print_warning ".env file already exists, skipping creation"
    fi
}

# Start the application
start_application() {
    print_status "Starting the application..."
    
    echo ""
    echo "🎉 Setup completed! Your application is ready."
    echo ""
    echo "To start the application:"
    echo "  cargo run"
    echo ""
    echo "Application will be available at: http://localhost:8000"
    echo ""
}

# Main execution function
main() {
    print_status "Starting automated setup for Universal API Testing Framework"
    
    # Install package manager
    install_package_manager
    
    # Install runtime and tools
    install_rust
    
    # Clone project and setup dependencies (this changes to project directory)
    setup_rust_project
    
    # Setup environment and database (now we're in the project directory)
    setup_environment
    setup_database
    
    # Start application
    start_application
}

# Execute main function
main "$@"
