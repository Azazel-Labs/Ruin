#!/usr/bin/env bash
# Builds the emulated reMarkable 2 as the Docker image `rm-docker`, from https://github.com/timower/rM-docker. That
# downloads reMarkable's system from reMarkable, and takes about ten minutes.
set -euo pipefail
recipe=$(mktemp -d)
trap 'rm -rf "$recipe"' EXIT
git clone -q https://github.com/timower/rM-docker.git "$recipe"
git -C "$recipe" checkout -q 4b6a612941cc29adc7ca23c1da38e641655d2ed2
# One of its steps starts from Debian 11, whose packages have moved to Debian's archive.
sed -i '/^# Install dependencies$/a RUN find /etc/apt -name "*.list" -o -name "*.sources" | xargs sed -i -E "s#(deb|security)\\.debian\\.org#archive.debian.org#" \&\& echo "Acquire::Check-Valid-Until \\"false\\";" > /etc/apt/apt.conf.d/99archive' "$recipe/Dockerfile"
grep -q archive.debian.org "$recipe/Dockerfile"
docker build -t rm-docker --target qemu-toltec "$recipe"
