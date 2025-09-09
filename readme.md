由于 workspace 不能嵌套，所以 workspace 的示例单独出来。

## flow

```
cargo new packages/app_one --vcs none
cargo new packages/app_two --vcs none
cargo new packages/shared_lib --lib --vcs none
```

### workspace.dependencies

没有直接的命令可以自动添加 workspace.dependencies。目前只能通过手动方式来管理 workspace.dependencies。

手动添加 workspace.dependencies

```toml
[workspace.dependencies]
rand = "0.9.2"
```

```toml
[dependencies]
rand = { workspace = true }
```

[How to add dependencies to workspace.dependencies using `cargo add`](https://stackoverflow.com/questions/76393896/how-to-add-dependencies-to-workspace-dependencies-using-cargo-add)

[add a flag to cargo add to put dependency in workspace and inherit it](https://github.com/rust-lang/cargo/issues/10608)

## 添加本地成员包到 workspace 中的指定包

```bash
cargo add --package app_one shared_lib
cargo add --package app_two shared_lib
```
