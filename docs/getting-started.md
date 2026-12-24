# Getting started

You need a recent stable Rust toolchain. On Linux, run
`scripts/install-linux-ci.sh` for the native development libraries. The crates
are not on crates.io yet, so work from a clone.

```sh
git clone https://github.com/kakaxvpn-ctrl/NullUI.git
cd NullUI
cargo run -p nullui-widgets --example glass
```

The [example](../crates/nullui-widgets/examples/glass.rs) shows a glass slider
and tab bar, including how to forward layout to widget entities. To create a new
application, see the [CLI guide](cli.md).
