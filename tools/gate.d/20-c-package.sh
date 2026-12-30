step "parts list and pkg-config file of the C package"
if have pkg-config && have gcc; then
  PKG_TMP=$(mktemp -d)
  python3 -I tools/make_sbom.py ricemath-czt-capi "$PKG_TMP/capi.cdx.json"
  test -s "$PKG_TMP/capi.cdx.json"
  mkdir -p "$PKG_TMP/pkg/include" "$PKG_TMP/pkg/lib"
  cp capi/include/*.h "$PKG_TMP/pkg/include/"
  cp target/release/libricemath_czt_capi.so "$PKG_TMP/pkg/lib/"
  python3 -I tools/c_pkg_config.py "$PKG_TMP/pkg" ricemath_czt_capi
  PKG_CONFIG_PATH="$PKG_TMP/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_czt_capi
  # shellcheck disable=SC2046
  gcc -std=c99 target/release/doc-example/example.c $(PKG_CONFIG_PATH="$PKG_TMP/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_czt_capi) -o "$PKG_TMP/example"
  LD_LIBRARY_PATH="$PKG_TMP/pkg/lib" "$PKG_TMP/example" | diff - target/release/doc-example/example.out
  rm -r "$PKG_TMP"
fi
