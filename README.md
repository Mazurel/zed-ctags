# Ctags LSP extension for Zed

Add ctags LSP server to your Zed editor for enhanced code navigation and symbol lookup.
Ctags generates an index of source code symbols (functions, classes, variables) to enable "go to definition" and symbol search features.
You can enable this server by referring to it as `ctags-lsp` in your Zed configuration.

## Features

- **Go to definition**: Jump directly to symbol definitions
- **Symbol search**: Find functions, classes, and variables across your workspace
- **Code navigation**: Navigate through your codebase efficiently
- **Workspace symbol lookup**: Search for symbols across all files in your project
- **Multi-language support**: Works with any language supported by ctags

## Installation

### 1. Install the Extension

Install this extension from the Zed extensions marketplace by searching for "ctags-lsp".

#### Installing locally (for dev needs)

To install this extension locally, you can first clone this repository, and then load it using `zed: install dev extension` action:

```shell
git clone https://github.com/mazurel/zed-ctags.git
```

TIP: You can see installation status by running `zed: open log`.

NOTE: You WILL need rustc compiler !

### 2. Install Ctags

This extension requires `ctags` to be installed on your system.

To install ctags, please refer to the official documentation: https://github.com/universal-ctags/ctags

## Zed Configuration

To enable `ctags-lsp` LSP for `C` language by default, add the following to your `settings.json`:

```json
{
  "languages": {
    "C": {
      "language_servers": ["ctags-lsp"]
    }
  }
}
```

You can also enable `ctags-lsp` for any other ctags-supported language by adding it to the `languages` configuration in your `settings.json`:

```json
  "languages": {
    "C": {
      "language_servers": ["ctags-lsp"]
    },
    "C++": {
      "language_servers": ["ctags-lsp"]
    },
    "Java": {
      "language_servers": ["ctags-lsp"]
    },
    "Python": {
      "language_servers": ["ctags-lsp"]
    }
  },
```

### Language Server Options

`ctags-lsp` accepts a few command line options, which can be set through the
`lsp.ctags-lsp.settings` object:

```json
{
  "lsp": {
    "ctags-lsp": {
      "settings": {
        "tagfile": "path/to/tags",
        "languages": "C,C++",
        "ctags_bin": "/opt/homebrew/bin/ctags",
        "jobs": 8
      }
    }
  }
}
```

| Key | Flag | Description |
| --- | --- | --- |
| `tagfile` | `--tagfile` | Use an existing tag file instead of scanning the worktree. Relative paths are resolved against the worktree root. |
| `languages` | `--languages` | Language filter passed through to ctags, e.g. `C,C++`. |
| `ctags_bin` | `--ctags-bin` | Path to a custom ctags binary. |
| `jobs` | `--jobs` | Number of parallel ctags workers. |

`tagfile` is useful when the symbols you need live outside the worktree — a
cross-compiler's headers, for example — since the built-in scan only covers
files below the worktree root. Note that the tag file is not regenerated
automatically, so it has to be refreshed when sources change.

For full control, `binary.arguments` bypasses the mapping above and is passed to
the server verbatim; `binary.path` runs your own `ctags-lsp` instead of the
downloaded one:

```json
{
  "lsp": {
    "ctags-lsp": {
      "binary": {
        "path": "/opt/homebrew/bin/ctags-lsp",
        "arguments": ["--tagfile=tags"]
      }
    }
  }
}
```

### Supported Languages

Ctags supports many programming languages including but not limited to:
- C/C++
- Java
- Python
- JavaScript
- TypeScript
- Go
- Rust
- PHP
- Ruby
- And many more...

### Project-specific Configuration

If you want to change these settings only for the current project, you can modify the `languages` configuration in your project's `.zed/settings.json` file.

For further reference, please see: https://zed.dev/docs/configuring-languages#choosing-language-servers

## Special thanks to

- [Universal Ctags](https://github.com/universal-ctags/ctags) for providing the ctags tool.
- [Ctags LSP](https://github.com/netmute/ctags-lsp) for providing the ctags LSP.
- [Zed](https://zed.dev) for providing the editor.
