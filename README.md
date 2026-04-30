# yomimasu

VOICEVOXに接続してNostrのkind:1イベントを読み上げるCLIアプリです。

※別途VOICEVOX(もしくはVOICEVOX Engine)を起動する必要があります。

設定ファイルは標準で以下に格納されます。

- Windows: `%USERPROFILE%\AppData\Local\yomimasu`
- Linux: `$XDG_CONFIG_HOME/yomimasu` or `$HOME/.config/yomimasu`
- macOS: `$HOME/Library/Application Support`

設定ファイルはTOML形式で記載してください。

```
Usage: yomimasu [OPTIONS]

Options:
  -c, --config <CONFIG>  設定ファイルのパス
  -h, --help             Print help
  -V, --version          Print version
```
