#!/usr/bin/env bash
# Fixed release names: the Go module path, the Go package comment file and the Ada package data.
# A change of any of these breaks users after the first release, so the gate fails on it.
# This file is sourced by tools/gate.sh (repository root, no cd here).

printf '\n== Go module path, Go package comment and Ada package names are the fixed names\n'
fail=0
check() {
  if ! eval "$2"; then
    echo "NAME CHECK FAILED: $1"
    fail=1
  fi
}

check "go/go.mod declares module ricemath.com/czt" \
  'head -n 1 go/go.mod | grep -qx "module ricemath.com/czt"'
check "go/doc.go has the package comment for package czt" \
  'grep -q "^// Package czt calculates" go/doc.go && grep -qx "package czt" go/doc.go'
check "go/doc.go names the README function table" \
  'grep -q "go/README.md" go/doc.go'
check "ada/alire.toml has name ricemath_czt" \
  'grep -qx "name = \"ricemath_czt\"" ada/alire.toml'
check "ada/alire.toml has the author Kevin J. Rice" \
  'grep -qx "authors = \[\"Kevin J. Rice\"\]" ada/alire.toml'
check "ada/alire.toml has licence MIT OR Apache-2.0" \
  'grep -qx "licenses = \"MIT OR Apache-2.0\"" ada/alire.toml'
check "Ada root package is Ricemath_Czt" \
  'grep -q "^package Ricemath_Czt" ada/src/ricemath_czt.ads'

if [ "$fail" -ne 0 ]; then false; fi
echo "names: ok"
