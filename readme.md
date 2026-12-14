# rust-book-exercises

My exercises while working through [The Rust Programming Language](https://doc.rust-lang.org/book/).
One crate per exercise, all in one Cargo workspace.

## Layout

```
rust-book-exercises/
├── Cargo.toml        # workspace only, no code
├── 01-ownership/
│   ├── SPEC.md       # starts with "Plan item: N"
│   ├── Cargo.toml
│   └── src/main.rs
└── 02-structs-enums/
```

## New exercise

```sh
cargo new 01-ownership --name ex01_ownership
# or, for a library with tests
cargo new --lib 01-ownership --name ex01_ownership
```

`--name` is needed because a package name can't start with a digit.
Cargo adds the crate to the workspace `members` automatically.

Then save the spec as `SPEC.md` in the new folder.

## Run and test

```sh
cargo run -p ex01_ownership
cargo test -p ex01_ownership
cargo clippy -p ex01_ownership
cargo test            # all exercises
```
