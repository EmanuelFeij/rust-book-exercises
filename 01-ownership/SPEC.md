Plan item: 1

# 01-ownership: charger status lines

A small CLI that reads charger status lines from stdin and reports on them,
without copying string data it doesn't need to.

## Input

One status line per line on stdin:

```
CP-1042 AVAILABLE 2026-12-15T10:00:00Z
CP-7 CHARGING 2026-12-15T10:00:03Z
CP-99
CP-1042 AVAILABLE 2026-12-15T10:05:00Z
```

Fields are separated by whitespace. A line may have fewer than 3 fields.

## Functions to write

1. `fn charger_id(line: &str) -> &str`
   First field. Empty string if the line is blank.
2. `fn status(line: &str) -> &str`
   Second field. Empty string if missing.
3. `fn count_status(lines: &[String], wanted: &str) -> usize`
   How many lines have that status.
4. `fn append_source(line: &mut String, source: &str)`
   Appends ` src=<source>` to the line in place.
5. `fn into_report(lines: Vec<String>) -> String`
   Takes ownership of all lines and returns them joined with `\n`.

## main

1. Read all stdin lines into a `Vec<String>` (owned).
2. Print `id=<id> status=<status>` for each line.
3. Print `AVAILABLE: <n>`.
4. Call `append_source` on every line with `"nap-nl"`.
5. Pass the vector to `into_report` and print the result.

## Constraints

- No `.clone()` anywhere.
- `charger_id`, `status` and `count_status` must not allocate
  (no `String::from`, `.to_string()`, `.to_owned()`, `format!`).
  What they return must be slices of the input.
- In `main`, leave two commented-out lines that would not compile,
  each with a one-line comment saying why:
  - using the vector after `into_report`
  - holding a `&str` from `charger_id` while calling `append_source` on the same line

## Tests (in `#[cfg(test)] mod tests` in main.rs)

1. `charger_id("CP-1042 AVAILABLE 2026-12-15T10:00:00Z") == "CP-1042"`,
   and the result points into the input:
   `std::ptr::eq(id.as_ptr(), line.as_ptr())`
2. `status("CP-7 CHARGING") == "CHARGING"` and `status("CP-99") == ""`
3. `count_status` on the 4 sample lines with `"AVAILABLE"` returns 2
4. `append_source` turns `"CP-1 FAULTED"` into `"CP-1 FAULTED src=nap-nl"`

## Stretch

Write `charger_id` and `status` without `split_whitespace`,
walking `line.as_bytes()` with indices like `first_word` in section 4.3.
Then call both functions with a `&String`, a string literal and a slice of a `String`
and check all three compile.

Try: `echo "CP-1 AVAILABLE" | cargo run -p ex01_ownership`
