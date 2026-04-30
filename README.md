# yomimasu

VOICEVOXに接続してNostrのkind:1イベントを読み上げるCLIアプリです。

※別途VOICEVOX(もしくはVOICEVOX Engine)を起動する必要があります。

設定ファイルは標準で以下に格納されます。

- Windows: `%USERPROFILE%\AppData\Local\yomimasu`
- Linux: `$XDG_CONFIG_HOME/yomimasu` or `$HOME/.config/yomimasu`
- macOS: `$HOME/Library/Application Support`

設定ファイルはTOML形式で記載してください。

## 設定ファイル例

```
relay_urls = [
    "wss://relay-jp.nostr.wirednet.jp/",
    "wss://yabu.me/",
    "wss://relay.damus.io/",
    "wss://nrelay-jp.c-stellar.net/",
    "wss://nos.lol/",
    "wss://r.kojira.io/",
]
npub = "npubxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
use_follow_list = true
voicevox_api_url = "http://localhost:50021"
voicevox_speaker = 3
```
