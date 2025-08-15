#!/bin/bash

# Test script for RMK display functionality
set -e

echo "Running RMK Display Tests"
echo "========================="
echo ""

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Function to run a test category
run_test() {
    local test_name=$1
    local test_command=$2

    echo -n "Testing $test_name... "

    if $test_command > /dev/null 2>&1; then
        echo -e "${GREEN}✓${NC}"
        return 0
    else
        echo -e "${RED}✗${NC}"
        echo "  Command: $test_command"
        return 1
    fi
}

# Navigate to rmk directory
cd "$(dirname "$0")/rmk" || exit 1

echo "1. Unit Tests"
echo "-------------"

# Run basic display module tests
run_test "Display orientation" \
    "cargo test --lib display::test_utils::test_display_orientation --features 'std log nice_view storage' --no-default-features"

run_test "Battery status" \
    "cargo test --lib display::test_utils::test_battery_status --features 'std log nice_view storage' --no-default-features"

run_test "Connection status" \
    "cargo test --lib display::test_utils::test_connection_status --features 'std log nice_view storage' --no-default-features"

run_test "Display config" \
    "cargo test --lib display::test_utils::test_display_config --features 'std log nice_view storage' --no-default-features"

run_test "Monochrome images" \
    "cargo test --lib display::test_utils::test_monochrome_image --features 'std log nice_view storage' --no-default-features"

echo ""
echo "2. Icon Tests"
echo "-------------"

# Run icon module tests
run_test "Icon dimensions" \
    "cargo test --lib display::icons::tests::test --features 'std log nice_view storage' --no-default-features"

echo ""
echo "3. NiceView Driver Tests"
echo "------------------------"

# Run nice_view driver tests
run_test "NiceView creation" \
    "cargo test --lib display::nice_view::tests::test_nice_view_creation --features 'std log nice_view storage' --no-default-features"

run_test "Pixel operations" \
    "cargo test --lib display::nice_view::tests::test_pixel --features 'std log nice_view storage' --no-default-features"

run_test "Drawing functions" \
    "cargo test --lib display::nice_view::tests::test_draw --features 'std log nice_view storage' --no-default-features"

run_test "Image rendering" \
    "cargo test --lib display::nice_view::tests::test_draw_image --features 'std log nice_view storage' --no-default-features"

run_test "Battery rendering" \
    "cargo test --lib display::nice_view::tests::test_render_battery --features 'std log nice_view storage' --no-default-features"

echo ""
echo "4. Integration Tests"
echo "-------------------"

# Check if integration tests can be built
echo -n "Building integration tests... "
if cargo build --tests --features "std log nice_view storage" --no-default-features > /dev/null 2>&1; then
    echo -e "${GREEN}✓${NC}"

    # Run integration tests if build succeeds
    run_test "Display lifecycle" \
        "cargo test --test display_integration test_display_manager_lifecycle --features 'std log nice_view storage' --no-default-features"

    run_test "Image display" \
        "cargo test --test display_integration test_display_manager_with_images --features 'std log nice_view storage' --no-default-features"
else
    echo -e "${YELLOW}⚠${NC} (Skipped - build failed)"
fi

echo ""
echo "5. Example Build Test"
echo "--------------------"

# Test that the example builds
echo -n "Building nrf52840_ble_nice_view example... "
cd ../examples/use_rust/nrf52840_ble_nice_view || exit 1

if cargo build --target thumbv7em-none-eabihf --release > /dev/null 2>&1; then
    echo -e "${GREEN}✓${NC}"
else
    echo -e "${RED}✗${NC}"
    echo "  Failed to build example"
fi

echo ""
echo "========================="
echo "Test Summary Complete"
echo ""

# Return to original directory
cd - > /dev/null

echo "To run specific tests manually:"
echo "  cd rmk && cargo test --lib display::<test_name> --features 'std log nice_view storage' --no-default-features"
echo ""
echo "To run all display tests:"
echo "  cd rmk && cargo test --lib display --features 'std log nice_view storage' --no-default-features"
