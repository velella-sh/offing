#!/usr/bin/env bash
set -euo pipefail

vhs_version=0.12.1
vhs_sha256=eb33787a5b1cebf91fe0b18bd231e2d71d36c1ff4babd99ddac1a6ab411efd10
ttyd_version=1.7.7
ttyd_sha256=8a217c968aba172e0dbf3f34447218dc015bc4d5e59bf51db2f2cd12b7be4f55

curl -fsSL --retry 3 -o "$RUNNER_TEMP/vhs.tar.gz" \
  "https://github.com/charmbracelet/vhs/releases/download/v${vhs_version}/vhs_${vhs_version}_Linux_x86_64.tar.gz"
echo "${vhs_sha256}  $RUNNER_TEMP/vhs.tar.gz" | sha256sum --check -
tar -xzf "$RUNNER_TEMP/vhs.tar.gz" -C "$RUNNER_TEMP" --strip-components=1 "vhs_${vhs_version}_Linux_x86_64/vhs"
curl -fsSL --retry 3 -o "$RUNNER_TEMP/ttyd" \
  "https://github.com/tsl0922/ttyd/releases/download/${ttyd_version}/ttyd.x86_64"
echo "${ttyd_sha256}  $RUNNER_TEMP/ttyd" | sha256sum --check -
# Large downloads from the runner's regional EC2 mirror can exhaust the job timeout.
sudo sed -i -E 's@https?://[^/]*ec2\.archive\.ubuntu\.com/ubuntu@https://archive.ubuntu.com/ubuntu@g' \
  /etc/apt/sources.list.d/ubuntu.sources
sudo apt-get update
sudo apt-get install -y --no-install-recommends ffmpeg fonts-jetbrains-mono
sudo install -m 0755 "$RUNNER_TEMP/vhs" "$RUNNER_TEMP/ttyd" /usr/local/bin/
vhs --version
ttyd --version
