# Source register

This folder tells where the method of each public function comes from.
`python3 -I tools/bibliography.py --check` tests it. `--write` makes the generated files.

## Files

- `works.toml`: one table for each work, for example `[brent1973]` (first author and year). Keys: `kind`
  (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist
  `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` is where the data were
  checked and the date, or `"no"`.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`. `["Type::*"]` covers
  the plain accessors of a type. Keys: `kind`, `method` (`docs/methods/<module>.md#<heading>`), `refs`, `note`.
  A ref is `{work, locator, read, via, role}`. `read` is `direct`, `via` (then `via` is the key of the work that
  was read) or `none`. `role` is formula, algorithm, constants, range or see-also.
- `kind` is published, textbook, derived, definition, algorithm, constants or same-as (`of` names the plain
  function; no refs).
- `../methods/<module>.md`: one `## <function>` section for each function that is not same-as: what it
  calculates, the equation with symbols and units, the steps of the code, the valid range and errors, and a line
  that starts with `Definition:` or `Derivation:` (for those two kinds) or the source.
- `../missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
- `first-gaps.txt`: the gap names at the start. It only gets shorter.

## When a function is complete

It is `definition` or `derived`, with the definition or a full derivation from stated starting equations in its
section; or another kind with one ref that has a locator and `read` direct or via; or same-as a complete function.
Fitted coefficients cannot be derived. A work that nobody read has `read = "none"` and `locator = "missing"`.

## Generated files

`works.bib`, `../pages/bibliography.md`, the `# References` part of each rustdoc, the Sources line of each
function in `../pages/functions.md`, and one line of `README.md`. Do not edit them by hand.

## Sources rule

Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works
whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard, a draft or a copy of one. A function
whose only named source is a paid standard stays in the gap list with the reason
"only a paid standard; closed by the owner's decision of 2026-12-25". No such function exists in this crate now.

## Spec citation gaps

The offline checkout has no copies of the three papers in `works.toml`.
Keep `read: none` and `locator: "missing"` until a permitted source is read.
A title, DOI, or page range alone does not prove that a formula was checked.

The eight specs have 27 missing locators:

| Spec | Entries that remain unread |
|---|---|
| `spec/band_frequencies.yaml` | The entry that names no source. |
| `spec/complex.yaml` | The entry that names no source. |
| `spec/czt.yaml` | Rabiner, Schafer and Rader 1969; Bluestein 1970; Bailey and Swarztrauber 1991; Wikipedia, Bluestein's FFT algorithm. |
| `spec/czt_direct.yaml` | The same three papers; Wikipedia, Chirp Z-transform. |
| `spec/czt_spiral.yaml` | The same three papers; Wikipedia, Z-transform. |
| `spec/frft.yaml` | The same three papers; Wikipedia, Discrete Fourier transform; Wikipedia, Discrete-time Fourier transform. |
| `spec/uncertainty.yaml` | The same three papers; Wikipedia, Propagation of uncertainty. |
| `spec/zoom_fft.yaml` | The same three papers; Wikipedia, Bluestein's FFT algorithm. |

The source rule does not permit the cited Wikipedia pages. Leave their entries
unread. The two entries that name no source also stay unchanged. Do not invent
an external citation for them.
