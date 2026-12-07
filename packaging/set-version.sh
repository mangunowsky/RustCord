#!/bin/sh
# Sets the workspace's version (the first `version = "..."` in Cargo.toml, under
# [workspace.package]) to $1, for a release build: every crate takes it from
# there, and the installer and packages are named after it. The workspace's own
# crates in Cargo.lock (no `source`, at the old version) get it too, so that
# `cargo build --locked` still builds. Run from the repository root.
set -eu
version="$1"
case "$version" in
    [0-9]*.[0-9]*.[0-9]*) ;;
    *) echo "Not a version: $version" >&2; exit 1 ;;
esac
old=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
awk -v v="$version" '!done && /^version = "/ { print "version = \"" v "\""; done = 1; next } { print }' Cargo.toml > Cargo.toml.new
mv Cargo.toml.new Cargo.toml
grep -q "^version = \"$version\"$" Cargo.toml
awk -v v="$version" -v old="$old" '
    function flush() {
        if (n && !source) for (i = 1; i <= n; i++) if (lines[i] == "version = \"" old "\"") lines[i] = "version = \"" v "\""
        for (i = 1; i <= n; i++) print lines[i]
        n = 0; source = 0
    }
    /^\[\[package\]\]/ { flush() }
    /^source = / { source = 1 }
    { lines[++n] = $0 }
    END { flush() }
' Cargo.lock > Cargo.lock.new
mv Cargo.lock.new Cargo.lock
echo "Version: $version"
