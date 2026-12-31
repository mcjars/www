#!/bin/sh

BUILD=$1
MEMORY=${2:-4096}
MCJARS_URL=${MCJARS_URL:-https://mcjars.app}

if [ -z "$BUILD" ]; then
	echo "Usage: <build> [memory in MB]"
	exit 1
fi

if ! command -v curl >/dev/null; then
	echo "curl is not installed"
	exit 1
fi

SCRIPT=$(mktemp)
trap 'rm -f "$SCRIPT"' EXIT

STATUS=$(curl -sSL -o "$SCRIPT" -w '%{http_code}' "$MCJARS_URL/api/v4/builds/$BUILD/script/bash?start=true&memory=$MEMORY")

if [ "$STATUS" != "200" ]; then
	case "$STATUS" in
		400|404) bash "$SCRIPT" ;;
		*) echo "Could not load the install script ($STATUS)" ;;
	esac
	exit 1
fi

echo "Install $(sed -n '2s/^# //p' "$SCRIPT") into $(pwd)?"
echo ""
echo "[y]es or [n]o"
read -r CONFIRM

if [ "$CONFIRM" != "y" ] && [ "$CONFIRM" != "yes" ] && [ "$CONFIRM" != "ye" ]; then
	echo "Installation cancelled"
	exit 1
fi

bash "$SCRIPT" || exit 1

echo ""
echo "To start the server, run ./start.sh"
echo "To stop the server, type 'stop' in the console or press Ctrl+C"
echo "To update the server, run this script with the new build"
