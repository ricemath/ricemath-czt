Status: draft for the owner. Not posted.

# Announcement of the Blood package ricemath_czt: draft

## Before a post, the owner checks

- [ ] The repository https://github.com/ricemath/ricemath-czt is public.
- [ ] The tag or the full commit of the install line exists. This run made no tag. `git tag -l` shows only `py-v0.1.0`. Replace `TAG_OR_FULL_COMMIT` in the install line with a tag or a full 40-character commit that exists.
- [ ] The rules of each venue were read again on the day of the post. No venue below was read in this run.
- [ ] The Blood version of the text is still the tested one: Blood 0.0.25, as `blood --version` gives.

Nothing was posted, sent or submitted in the run that wrote this file. No account was made.

## Venues

The run had no web access. Every venue below is marked `not read in this run`. No link or rule of a venue is stated as a fact here.

The compiler and the repository state these facts, read on 2027-01-01:

- `blood guide packages` says that Blood has no central registry. A package is published by a Git push and a tag. Others add it with `github:owner/repo@tag`.
- `blood --version` gives `blood 0.0.25 (store vintage #e480e909)`.
- The repository's own tag list (`git tag -l`) holds only `py-v0.1.0`.

### 1. Blood project README

- Name: Blood project README.
- Link: https://github.com/anomalyco/blood (the link of the task; not read in this run).
- What it is: the main page of the Blood project. Not read in this run.
- Who may post: not read in this run.
- Posting rules and the link of the rules page: not read in this run.
- Account needed: not read in this run.
- Form wanted (length, title, tags): not read in this run.
- Date read: not read in this run.

### 2. Blood contribution rules

- Name: contribution rules of the Blood project.
- Link: not read in this run.
- What it is: not read in this run.
- Who may post: not read in this run.
- Posting rules and the link of the rules page: not read in this run.
- Account needed: not read in this run.
- Form wanted (length, title, tags): not read in this run.
- Date read: not read in this run.

### 3. Blood project discussions

- Name: discussions of the Blood project.
- Link: not read in this run.
- What it is: not read in this run.
- Who may post: not read in this run.
- Posting rules and the link of the rules page: not read in this run.
- Account needed: not read in this run.
- Form wanted (length, title, tags): not read in this run.
- Date read: not read in this run.

### 4. Blood list of packages

- Name: list of packages of Blood.
- Link: not read in this run.
- What it is: not read in this run. The command `blood guide packages` is the only list read here, and it describes the packages but names no list of packages.
- Who may post: not read in this run.
- Posting rules and the link of the rules page: not read in this run.
- Account needed: not read in this run.
- Form wanted (length, title, tags): not read in this run.
- Date read: not read in this run.

### 5. Chat or forum linked from the Blood project

- Name: not named. No page of the Blood project was read in this run.
- Link: not read in this run.
- What it is: not read in this run.
- Who may post: not read in this run.
- Posting rules and the link of the rules page: not read in this run.
- Account needed: not read in this run.
- Form wanted (length, title, tags): not read in this run.
- Date read: not read in this run.

A general place for news of programming languages is not listed: no page of the Blood project that was read names one.

## Texts

### Short text (at most 280 characters)

ricemath_czt is a native Blood package for the chirp z-transform, zoom FFT and uncertainty. It has no C code. 16 functions are ported, each with an f64 and an f32 form. Tested with Blood 0.0.25, which is pre-alpha. Licence: MIT or Apache-2.0.

### One-paragraph text

ricemath_czt is a Blood package that finds the frequencies in a sampled signal, and lets you choose them. It is a chirp z-transform, with a zoom FFT for one band, a spiral transform and the uncertainty of each result. The package is native Blood: it declares `caps: []` and has no C code. Each ported function gives the same bits as the Rust library in the tests of the repository. Sixteen functions are ported, each with an f64 form and an f32 form. Not ported: `zoom_fft_u` and the number forms with the endings `_ratio`, `_i64`, `_u` and `_propagate`. The package is tested with Blood 0.0.25. Blood is pre-alpha and changes often, and this package is young (version 0.1.0). The licence is MIT or Apache-2.0, at your option. To add the package, run `blood pkg add github:ricemath/ricemath-czt@TAG_OR_FULL_COMMIT --path blood/czt`. Report a fault at https://github.com/ricemath/ricemath-czt.

### Long text

Title: ricemath_czt: a chirp z-transform package for Blood

ricemath_czt is a package for the Blood language. It finds which frequencies a sampled signal contains, and it lets you pick the frequencies yourself. You can zoom into a narrow band with a zoom FFT, or follow a spiral in the complex plane. You can also get the uncertainty of each result when the input samples are uncertain.

The package is native Blood. Its manifest declares `caps: []`, so it asks the host for no access. It has no C code, and it calls no C library and no Rust library.

Each ported function gives the same bits as the Rust library in the tests of the repository. The tests compare the two results bit for bit.

Sixteen functions are ported. Each one has a form for f64 and a form with the ending `_f32` for f32. Four functions and number forms are not ported yet. The port does not have `zoom_fft_u`, because Blood 0.0.25 cannot make a mutable tuple of two slice views that its output needs. It also does not have the number forms with the endings `_ratio`, `_i64`, `_u` and `_propagate`.

The package is tested with Blood 0.0.25 only. Blood is pre-alpha. It changes often, and it is not for production use. This package is young: its version is 0.1.0.

The licence is MIT or Apache-2.0, at your option.

To add the package, run:

```sh
blood pkg add github:ricemath/ricemath-czt@TAG_OR_FULL_COMMIT --path blood/czt
```

Report a fault at https://github.com/ricemath/ricemath-czt.

## Truth list

Each statement and number of the texts, and the file that proves it:

- Native Blood package, `caps: []`, no C code, name `ricemath_czt`: `blood/czt/package.blood`.
- The package calls no C library and no Rust library: `blood/README.md`, section "What it does".
- Each ported function gives the same bits as the Rust library in the tests: `blood/czt/fast_tests.blood` (test "fast versus direct Rust length edges f64"), `blood/czt/complex_tests.blood` (bit checks); the gate step `tools/check_blood.sh` runs `examples/blood_table.rs`. The claim covers every ported function only as far as those tests go. The owner checks it before a post.
- Chirp z-transform, zoom FFT, spiral transform, uncertainty: `README.md` line 7 (chirp z-transform); `blood/README.md` sections "zoom_fft", "czt_spiral", "czt_u".
- Sixteen ported functions, each with an f64 and an f32 form: sixteen `### ` headings in `blood/README.md` under "Functions"; the f32 form named in `blood/README.md` "What it does".
- Not ported: `zoom_fft_u` and the number forms with the endings `_ratio`, `_i64`, `_u` and `_propagate`, and the reason for `zoom_fft_u`: the line `Not in this language:` of `blood/README.md`.
- Tested with Blood 0.0.25 only; Blood is pre-alpha, changes often, and is not for production use: `blood/README.md` (the bold line under the title).
- Blood version 0.0.25: `blood --version` output (run in this run); `blood/PERFORMANCE.md` "Environment of the baseline".
- Version 0.1.0: `blood/czt/package.blood` (`version: "0.1.0"`).
- Young package: `blood/czt/package.blood` version 0.1.0 and `blood/README.md` "Release notes" (first release of the Blood package, 0.1.0).
- Licence MIT or Apache-2.0, at your option: `README.md` line 98 and line 108; `LICENSE-MIT`; `LICENSE-APACHE`.
- Install line: `blood/README.md` "Install" (the same line). `TAG_OR_FULL_COMMIT` is the placeholder of that line. It has no tag yet: `git tag -l` shows only `py-v0.1.0`.
- No package registry; a package is published by a Git push and a tag: output of `blood guide packages` (this run).
- Report a fault at the repository: `https://github.com/ricemath/ricemath-czt` is the repository link in `blood/README.md` (the "Source" section). The repository names no issue page; the owner chooses the place.
- Speed: no speed number is in the texts. `blood/PERFORMANCE.md` holds a baseline only, measured on one computer.
