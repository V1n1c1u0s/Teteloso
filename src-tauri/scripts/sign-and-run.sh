#!/bin/sh
set -e
if [ -n "$APPLE_DEV_IDENTITY" ]; then
  codesign --force --sign "$APPLE_DEV_IDENTITY" --identifier com.teteloso.desktop "$1"
fi
exec "$@"