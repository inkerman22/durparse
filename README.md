# durparse

Small CLI that turns human durations like `1h30m` into seconds, and back again.
It started as a replacement for a pile of shell arithmetic in my profile
scripts, so the parsing rules stay boring on purpose.

## What it does

- Reads one duration argument and sums every `number + unit` pair in it.
- Units: `w`, `d`, `h`, `m`, `s` plus the longer `week`, `day`, `hour`, `min`, `sec`.
- A bare number with no unit counts as seconds, so `1h30` is 3630.
- Pairs can be glued together or split with a space, comma, or underscore.
- `--to` converts the total to `sec`, `min`, `hour`, or `day`, rounding down.
- Bad input exits `2` and prints the reason on stderr.

## Usage

```
cargo run --quiet -- 1h30m --to sec
5400
```

```
cargo run --quiet -- 2d4h --to hour
52
```

Unit lookups go through a `HashMap` index that is built once per process, which
keeps repeated parses cheap for scripts that loop over a list of durations.

## Edge cases

- Overflow past `u64` is an error, never a wrapped value.
- Empty input is an error rather than zero.
- Unknown suffixes list the offending text in the message.

## Caveats

- No fractions: write `1h30m`, not `1.5h`.
- Units must be lowercase.
- Months and years are left out because they are not fixed lengths.

## Tests

```
cargo test
```
