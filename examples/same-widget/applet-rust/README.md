# Level 2: with the contract's Rust types

**What it adds over the SDKs:** the `sitroom-contract` types are the contract itself, so a view with a
missing field or a wrong type doesn't compile. It builds to one program with no runtime.

**What it costs:** the most lines, since every field of a widget is written out, and there is no SDK to
run the loop. It needs a build: `cargo build --release -p queue-applet`.

`tests/same_view.rs` is the test that compares every version.

[All versions compared](../README.md)
