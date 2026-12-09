# unlucky-commit

Make your git commits unlucky!

An “enhanced” fork of
[lucky-commit](https://github.com/not-an-aardvark/lucky-commit).

## Use of Spicy Autocomplete

![Louis Tully from Ghostbusters saying “Yes, have some!”](.assets/yes_have_some.jpg)

Only on the code, though. The post-fork changes to the README are 100% organic.

## WTF‽

With this simple tool, you can manipulate your git commit hashes in various
ways.

```bash
$ git log
1f6383a Some commit

$ unlucky-commit 0000000
$ git log
0000000 Some commit

$ unlucky-commit 8675309
$ git log
8675309 Some commit

$ unlucky-commit 0epn+
$ git log
0e42384 Some commit

$ unlucky-commit pepn+
$ git log
5e19514 Some commit

$ unlucky-commit pn+
$ git log
2851945 Some commit

$ unlucky-commit xxxxxxx
$ git log
acedeff Some commit

$ unlucky-commit 0oooooo
$ git log
0175742 Some commit
```

As a demonstration, see the latest commits in this repository.

## Word mode (1337 speak)

```bash
$ unlucky-commit --word        # or: --word 8 for an 8-nibble hash
🎩 f1099ed = "flogged" (2795 words in the dictionary, hash #3 in your hall of fame)
```

Rewrites `HEAD` to a random hash spelled by one or more words from
`/usr/share/dict/words` (override with `UNLUCKY_WORDLIST`), using letter-for-digit
substitutions (`a`→`4`, `b`→`8`/`6`, `e`→`3`, `g`→`9`/`6`, `i`/`l`→`1`, `o`→`0`,
`q`→`9`, `s`→`5`, `t`→`7`, `z`→`2`; `c`, `d`, `f` stay). Prefixes already used are
recorded in `.git/unlucky-words`, and any prefix that already names a git object
is skipped. To do this on every commit:

```bash
printf '#!/bin/sh\nunlucky-commit --word\n' > .git/hooks/post-commit && chmod +x .git/hooks/post-commit
```

## Date mode

* `unlucky-commit --date`: hash starts with today's date as `YYYMMDD`, i.e. the
  year without its millennium (2026-12-09 → `0261209`).
* `unlucky-commit --time`: hash starts with `YY`, the month as one hex digit
  (`1`-`9`, `a`=Oct, `b`=Nov, `c`=Dec), then `DDHHmm` (2026-12-09 10:17 →
  `26c091017`). That is 9 fixed nibbles, so expect a few minutes on a CPU.

* `unlucky-commit --day`: `YYMMDD` plus a per-day counter digit, in the order
  `a`-`f`, then `0`-`9` (2026-12-09 → `261209a`, `261209b`, ...). A counter is
  only used up by earlier commits in the history, so re-running on the same commit
  keeps its counter. Up to 16 distinct hashes per day.

Local time is used. `--date` and `--time` prefixes are not tracked: commits made
within the same day (or minute) will share a prefix.

## How?

`unlucky-commit` amends your commit messages by adding a few characters of
various types of whitespace, and keeps trying new messages until it finds
a good hash. By default, it will look for a commit hash starting with seven
letters.

To find something else, specify what you want!

Commit hash specifiers - implicitly anchored to the start:

* `_`: Any nybble from `0`-`9`, `a`-`f`.
* `n`: Any nybble from `0`-`9`.
* `o`: Any nybble from `0`-`7`.
* `p`: Any nybble from `1`-`9`.
* `x`: Any nybble from `a`-`f`.
* `0`-`9`, `a`-`f`: That specific nybble.
* `+`: Previously specified nybble class repeated to fill out the *full* hash.

Examples:

* `unlucky-commit nnnnnnn`: Find a commit hash starting with seven digits.
* `unlucky-commit _+0000`: Find a commit hash ending with `0000`.
* `unlucky-commit 0en+`: Find a hash of the form `0e` followed by only
  digits, which compares equal to `0` under PHP's loose comparison rules. Any
  lulz this causes are strictly the user’s responsibility.

## Why?

Lol. Rofl. Lmao.

## Installation

* Make sure you have `rustc` and `cargo` installed. Installation instructions
  can be found [here](https://doc.rust-lang.org/book/ch01-01-installation.html).
* Run `cargo install unlucky-commit --locked`

Depending on your `cargo` setup, this will usually add the binary to your
`$PATH`. You can then use it by running `unlucky-commit`.

Alternatively, you can build from source:

```
git clone https://github.com/ryancdotorg/unlucky-commit
cd unlucky-commit/
cargo build --release
```

This will create the `unlucky-commit` binary (`unlucky-commit.exe` on Windows)
in the `target/release` directory. You can move this to wherever you want, or
set up an alias for it.

### Troubleshooting linker errors

By default, `unlucky-commit` links with your system’s OpenCL headers and runs
on a GPU. This makes it significantly faster.

However, if you encounter a linker error along the lines of
`/usr/bin/ld: cannot find -lOpenCL`, there are a few workarounds:

* Compile `unlucky-commit` without OpenCL by adding the flag
  `--no-default-features` to your install or build command (i.e.
  `cargo install unlucky-commit --locked --no-default-features` or
  `cargo build --release --no-default-features`). This will make
  `unlucky-commit` fall back to a multithreaded CPU implementation. The CPU
  implementation is about 20× slower on the original author’s laptop, but
  depending on what you’re planning to use the tool for, there’s a good chance
  it’s fast enough anyway.

    This is the recommended approach if you just want a stable build, and you
    don’t need the extra performance from GPUs.
* You can try installing the OpenCL libraries for your system. The instructions
  for this will vary by OS (see e.g.
  [here](https://software.intel.com/content/www/us/en/develop/articles/opencl-drivers.html)).

### Distro packages

I can’t be arsed, and I’d say I’m sorry for that, but it would be a lie.

## Performance

`unlucky-commit`’s performance is determined by how powerful your computer is,
whether you GPG-sign your commits, and whether you use experimental git
features.

Note that the default commit hash specifier requires trivial compute and is
perceptually instant on a potato.

### Hash rate

`unlucky-commit`’s main bottleneck is SHA1 throughput. The default hash prefix
of `xxxxxxx` has length 7, and on average needs to compute (⅜)⁻⁷ ≈ 959 SHA1
hashes.

For non-GPG-signed commits, `unlucky-commit` adds its whitespace to a
64-byte-aligned block at the very end of the commit message. Since everything
that precedes the whitespace is constant for any particular commit, this allows
`unlucky-commit` to cache the SHA1 buffer state and only hash a single 64-byte
block on each attempt. For an average-sized commit, this speeds up the search
by a factor of ~5 over the naive approach of hashing the entire commit on each
attempt.

Hash searching is extremely parallelizable, and `unlucky-commit` takes
advantage of this by running on a GPU. When no GPU is available, it falls back
to a multithreaded CPU implementation.

The GPU on the original author’s 2021 MacBook Pro can compute about 1.5 billion
single-block hashes per second. As a result, the theoretical average time to
find a `0000000` commit hash on the original author’s laptop is
(16⁷ hashes) / (1500000000 hashes/s) = **0.18 seconds**. You can estimate the
average time for your computer by running `time unlucky-commit --benchmark`.

Outside of hashing, the tool also has to do a constant amount of I/O (e.g.
spawning `git` a few times), resulting in an observed average time on the
original author’s laptop of about 0.24 seconds.

### GPG signatures

For GPG-signed commits, the commit message is part of the signed payload, so
`unlucky-commit` can’t edit the commit message without making the signature
invalid. Instead, it adds its whitespace to the end of the signature itself.
Since the signature precedes the commit message in git’s commit encoding, this
requires `unlucky-commit` to do more work on each attempt (it can’t cache the
SHA1 buffer state as effectively, and it needs to rehash the commit message
every time). As a result, the performance for GPG-signed commits depends on the
length of the commit message. This multiplies the average search time by
roughly `1 + ceiling(commit message length / 64 bytes)`.

### SHA256 repositories

Finally, `unlucky-commit` also supports git repositories using the
[experimental sha256 object format](https://git-scm.com/docs/hash-function-transition/).
If `unlucky-commit` detects that it’s being run in a repository with sha256
objects, it will automatically customize the sha256 shorthash of the commit at
`HEAD`, rather than the sha1 shorthash. The hash rate for sha256 is a bit
slower than the hash rate for sha1.

If you’re wondering whether your repository uses sha256, then it probably
doesn’t. At the time of writing, this is a highly experimental feature and is
very rarely used.

## Related projects

* [`every-git-commit-shorthash`](https://github.com/not-an-aardvark/every-git-commit-shorthash)
