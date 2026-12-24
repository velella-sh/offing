#!/bin/sh
# Dev Container feature install. Option names arrive as uppercased environment variables.
set -eu

package="@velella/offing@${VERSION}"
# CI drops a candidate `npm pack` tarball beside this script; the published feature ships none.
if [ -f offing.tgz ]; then package="$PWD/offing.tgz"; fi
npm install --global --ignore-scripts --no-fund --no-audit "$package"

share="${OFFING_SHARE:-/usr/local/share/offing}"
command=":"
if [ "${SCANONCREATE}" = "true" ]; then command="offing scan"; fi
mkdir -p "$share"
printf '#!/bin/sh\n%s\n' "$command" > "$share/post-create.sh"
chmod 755 "$share/post-create.sh"
