# NullUI CLI

The `nullui` binary creates and runs native Rust NullUI applications.

```sh
cargo install --path crates/nullui-cli --locked
nullui doctor
nullui init --dir my-app
cd my-app
nullui run
nullui build release
```

A generated app needs the matching NullUI crates to be published, or patched to
a local checkout, before it can build.

| Command | Action |
| --- | --- |
| `nullui init [--dir PATH] [--name NAME] [--feature tasks]` | Create an app |
| `nullui check [path] [--json]` | `cargo check` |
| `nullui format [path] [--check]` | `cargo fmt` |
| `nullui build [path] [dev\|release]` | `cargo build` |
| `nullui run [path] [dev\|release]`, `nullui dev [path]` | `cargo run` |
| `nullui icon <source.png>` | Generate desktop icons |
| `nullui update [--check]` | Update the CLI |
