#!/bin/sh
# An extracted or integrated nightly AppImage also uses the nightly launch profile.
set -eu
app_dir="$(dirname -- "$(readlink -f -- "$0")")"

nightly_dir() {
  printf '%s/photoz-nightly\n' "${XDG_DATA_HOME:-${HOME:?HOME is required}/.local/share}"
}

run_cli() {
  unset ARGV0 PHOTOZ_NIGHTLY_APPIMAGE_CLI_DEFAULT
  # Match the nightly distro wrappers and pass explicit overrides through to the CLI.
  if [ "${PHOTOZ_CONFIG_DIR+x}" != x ]; then
    PHOTOZ_CONFIG_DIR="$(nightly_dir)"
    export PHOTOZ_CONFIG_DIR
  fi
  if [ -n "${XDG_DATA_HOME:-${HOME-}}" ] && [ "$PHOTOZ_CONFIG_DIR" = "$(nightly_dir)" ]; then
    PHOTOZ_NIGHTLY_APPIMAGE_CLI_DEFAULT="$PHOTOZ_CONFIG_DIR"
    export PHOTOZ_NIGHTLY_APPIMAGE_CLI_DEFAULT
  fi
  exec "$app_dir/usr/bin/photoz-cli" "$@"
}

if [ "${1-}" = --cli ]; then
  shift
  run_cli "$@"
fi
case "${ARGV0:-}" in
  photoz-cli | */photoz-cli) run_cli "$@" ;;
esac

case "${1-}" in
  # The Launcher already named the profile. A plain version query uses no profile.
  --launch-profile | --version | -V)
    unset PHOTOZ_NIGHTLY_APPIMAGE_CLI_DEFAULT
    exec "$app_dir/usr/bin/photoz-nightly-bin" "$@"
    ;;
esac

# The CLI relaunch inherits its settings. Clear the override only when both stages
# select the same default root. The desktop still validates the profile argument.
profile_root="$(nightly_dir)"
if [ "${PHOTOZ_NIGHTLY_APPIMAGE_CLI_DEFAULT-}" = "$profile_root" ] &&
   [ "${PHOTOZ_CONFIG_DIR-}" = "$profile_root" ]; then
  unset PHOTOZ_CONFIG_DIR
fi
unset PHOTOZ_NIGHTLY_APPIMAGE_CLI_DEFAULT
exec "$app_dir/usr/bin/photoz-nightly-bin" \
  --launch-profile nightly-v1 --profile-root "$profile_root" -- "$@"
