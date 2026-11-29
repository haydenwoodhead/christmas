#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

ELF_PATH="target/thumbv6m-none-eabi/release/firmware"
UF2_PATH="target/thumbv6m-none-eabi/release/firmware.uf2"
MOUNT_POINT="/Volumes/RPI-RP2"
FLASHED_COUNT=0

trap 'echo ""; echo "Batch flash stopped. Flashed $FLASHED_COUNT board(s)."; exit 0' INT

echo "Building release firmware..."
cargo build --release

echo "Generating UF2 image..."
elf2uf2-rs "$ELF_PATH" "$UF2_PATH"

echo ""
echo "Ready for batch flash."
echo "Plug in each board (in BOOTSEL mode or with blank flash) one at a time."
echo "Press Ctrl+C to stop."
echo ""

while true; do
  NEXT=$((FLASHED_COUNT + 1))
  echo "[#$NEXT] Waiting for $MOUNT_POINT..."
  while [ ! -f "$MOUNT_POINT/INFO_UF2.TXT" ]; do
    sleep 0.25
  done

  echo "[#$NEXT] Flashing..."
  cp "$UF2_PATH" "$MOUNT_POINT/"
  sync
  FLASHED_COUNT=$NEXT

  printf '\a'
  if command -v afplay >/dev/null 2>&1 && [ -f /System/Library/Sounds/Glass.aiff ]; then
    afplay /System/Library/Sounds/Glass.aiff >/dev/null 2>&1 &
  fi

  echo "[#$NEXT] Done! Unplug board (waiting for $MOUNT_POINT to disconnect)..."
  while [ -d "$MOUNT_POINT" ]; do
    sleep 0.25
  done
  echo ""
done
