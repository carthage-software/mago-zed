# Mago for Zed

This extension runs [Mago]'s language server in [Zed], so you get diagnostics,
quick fixes, completion, hover, navigation, rename and formatting in PHP files.
The server is [experimental]: its features and settings may change in any Mago
release.

## Setup

1. Install Zed's PHP extension and this one.
2. Install Mago 1.70.0 or later, the first version with a language server:

   ```sh
   composer require --dev carthage-software/mago
   ```

   A global install works too. The extension runs `vendor/bin/mago`, or the `mago`
   on your `PATH` if the project has none. If your `composer.json` sets `bin-dir`
   or `vendor-dir`, it looks there instead.

3. By default, Zed runs Phpactor for PHP as well. To use only Mago, add this to
   your Zed settings:

   ```json
   {
     "languages": {
       "PHP": {
         "language_servers": ["mago"]
       }
     }
   }
   ```

   To run Mago next to another server, list both: `["mago", "intelephense"]`.

## Settings

These go in your Zed settings, or in `.zed/settings.json` if they're for one
project. When you save a change under `lsp`, Zed restarts the server.

### Configuration file

Mago reads `mago.toml` at the root of the project. If yours is elsewhere, give
its path from the root:

```json
{
  "lsp": {
    "mago": {
      "initialization_options": {
        "config": "config/mago.toml"
      }
    }
  }
}
```

### Other flags

`arguments` replaces every argument the extension passes to Mago, including your
`config` setting. Add `language-server` yourself, with [global options] such as
`--config` before it and [server flags] after it:

```json
{
  "lsp": {
    "mago": {
      "binary": {
        "arguments": ["--config", "config/mago.toml", "language-server", "--no-linter"]
      }
    }
  }
}
```

### Another binary

If you set `path`, Zed runs that binary without asking the extension, so nothing
checks its version and `config` has no effect. You have to set `arguments` too:

```json
{
  "lsp": {
    "mago": {
      "binary": {
        "path": "/opt/mago/bin/mago",
        "arguments": ["language-server"]
      }
    }
  }
}
```

### Format on save

```json
{
  "languages": {
    "PHP": {
      "format_on_save": "on",
      "formatter": { "language_server": { "name": "mago" } }
    }
  }
}
```

## When something is wrong

If the server doesn't start, run `zed: open log` from the command palette. Once
it's running, `dev: open language server logs` shows its output.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) says how to build and test the extension, and
how to try your copy in Zed.

## License

MIT. The highlight query comes from [tree-sitter-php], also MIT.

[experimental]: https://mago.carthage.software/latest/en/tools/language-server/
[global options]: https://mago.carthage.software/latest/en/fundamentals/command-line-interface/#global-options
[Mago]: https://mago.carthage.software/
[server flags]: https://mago.carthage.software/latest/en/tools/language-server/#command-flags
[tree-sitter-php]: https://github.com/tree-sitter/tree-sitter-php
[Zed]: https://zed.dev/
